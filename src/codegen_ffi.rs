//! The JSON bridge for Go, Ruby and Java: the port is plain Rust over serde types, and one
//! dispatcher takes a function name and its arguments as JSON and answers
//! `{"ok": value}`, `{"error": message}` or `{"panic": message}`.
//!
//! Go and Ruby reach the dispatcher through two C functions, `rust_anything_call` and
//! `rust_anything_free`; Java through one JNI method. The language side is a generated wrapper with
//! the original names and signatures, so callers do not change.

use crate::MIN_RUST;
use std::fmt::Write as _;

use crate::bridge::Manifest;
use crate::codegen::{PortApi, PortFn};
use crate::codegen_go::{GoStringShape, go_string_shape};
use crate::lang::Lang;
use crate::ts::exports::ExportedFn;

/// The Cargo feature that owns the process-global native bridge symbols. It is on by default for
/// a standalone bridge; crates used as Rust dependencies disable default features so only the
/// final bridge exports them (and owns its allocator).
pub const BRIDGE_EXPORTS: &str = "bridge-exports";

/// How a wrapper class or package names the JNI entry point: `rust-anything.<Lib>Native`.
pub fn java_native_class(m: &Manifest) -> String {
    let mut out = String::new();
    for part in m.lib_name().split('_') {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    format!("{out}Native")
}

fn arg_expr_for(shape: GoStringShape, ty: &str, i: usize) -> String {
    let base = ty.trim().strip_prefix("&mut ").unwrap_or(ty.trim());
    match (shape, base) {
        (GoStringShape::Scalar, "Vec<u8>") => return format!("go_bytes_arg(args, {i})?"),
        (GoStringShape::Scalar, "Option<Vec<u8>>") => {
            return format!("opt_go_bytes_arg(args, {i})?");
        }
        (GoStringShape::Seq, "Vec<Vec<u8>>") => return format!("go_bytes_vec_arg(args, {i})?"),
        (GoStringShape::Seq, "Option<Vec<Vec<u8>>>") => {
            return format!("opt_go_bytes_vec_arg(args, {i})?");
        }
        _ => {}
    }
    match base {
        "f64" => format!("num(args, {i})?"),
        "Option<f64>" => format!("opt_num(args, {i})?"),
        "Vec<f64>" => format!("num_vec(args, {i})?"),
        "Option<Vec<f64>>" => format!("opt_num_vec(args, {i})?"),
        _ => format!("arg(args, {i})?"),
    }
}

#[cfg(test)]
fn arg_expr(ty: &str, i: usize) -> String {
    arg_expr_for(GoStringShape::None, ty, i)
}

fn out_expr_for(shape: GoStringShape, f: &PortFn) -> &'static str {
    match (shape, f.ret.as_str()) {
        (GoStringShape::Scalar, "Vec<u8>") => return "out_go_bytes(&out)",
        (GoStringShape::Scalar, "Option<Vec<u8>>") => {
            return "out.as_deref().map_or(Value::Null, out_go_bytes)";
        }
        (GoStringShape::Seq, "Vec<Vec<u8>>") => {
            return "Value::Array(out.iter().map(Vec::as_slice).map(out_go_bytes).collect())";
        }
        (GoStringShape::Seq, "Option<Vec<Vec<u8>>>") => {
            return "out.as_ref().map_or(Value::Null, |v| Value::Array(v.iter().map(Vec::as_slice).map(out_go_bytes).collect()))";
        }
        _ => {}
    }
    match f.ret.as_str() {
        "f64" => "out_num(out)",
        "Option<f64>" => "out.map_or(Value::Null, out_num)",
        "Vec<f64>" => "Value::Array(out.into_iter().map(out_num).collect())",
        "Option<Vec<f64>>" => {
            "out.map_or(Value::Null, |v| Value::Array(v.into_iter().map(out_num).collect()))"
        }
        "()" => "Value::Null",
        _ => "serde_json::to_value(out).map_err(|e| e.to_string())?",
    }
}

#[cfg(test)]
fn out_expr(f: &PortFn) -> &'static str {
    out_expr_for(GoStringShape::None, f)
}

/// A port value as JSON, by its type: floats keep NaN, infinities and -0.
fn json_of_for(shape: GoStringShape, ty: &str, x: &str) -> String {
    let base = ty.trim().strip_prefix("&mut ").unwrap_or(ty.trim());
    match (shape, base) {
        (GoStringShape::Scalar, "Vec<u8>") => return format!("out_go_bytes(&{x})"),
        (GoStringShape::Scalar, "Option<Vec<u8>>") => {
            return format!("{x}.as_deref().map_or(Value::Null, out_go_bytes)");
        }
        (GoStringShape::Seq, "Vec<Vec<u8>>") => {
            return format!(
                "Value::Array({x}.iter().map(Vec::as_slice).map(out_go_bytes).collect())"
            );
        }
        (GoStringShape::Seq, "Option<Vec<Vec<u8>>>") => {
            return format!(
                "{x}.as_ref().map_or(Value::Null, |v| Value::Array(v.iter().map(Vec::as_slice).map(out_go_bytes).collect()))"
            );
        }
        _ => {}
    }
    match base {
        "f64" => format!("out_num({x})"),
        "Option<f64>" => format!("{x}.map_or(Value::Null, out_num)"),
        "Vec<f64>" => format!("Value::Array({x}.iter().map(|n| out_num(*n)).collect())"),
        "Option<Vec<f64>>" => format!(
            "{x}.as_ref().map_or(Value::Null, |v| Value::Array(v.iter().map(|n| out_num(*n)).collect()))"
        ),
        _ => format!("serde_json::to_value({x}).map_err(|e| e.to_string())?"),
    }
}

/// The local an argument is read into: `ra0`, `ra1`, ... The name is the generator's, not the
/// port's, so a parameter the caller named cannot take it. A port parameter called `args` used to
/// be the binder too, which hid the dispatcher's own argument slice for every argument read after
/// it, and one called `arg` hid the helper that reads an argument: the crate did not compile.
fn binder(index: usize) -> String {
    format!("ra{index}")
}

fn param_shapes(m: &Manifest, f: &PortFn) -> (Vec<GoStringShape>, GoStringShape) {
    if m.language != Lang::Go {
        return (Vec::new(), GoStringShape::None);
    }
    m.exports
        .iter()
        .find(|e| e.name == f.js_name)
        .map_or((Vec::new(), GoStringShape::None), export_shapes)
}

fn export_shapes(export: &ExportedFn) -> (Vec<GoStringShape>, GoStringShape) {
    let params = export
        .params
        .iter()
        .map(|p| go_string_shape(&p.ts_type))
        .collect();
    (params, go_string_shape(&export.returns))
}

fn read_args(shapes: &[GoStringShape], f: &PortFn) -> String {
    let args: Vec<String> = f
        .params
        .iter()
        .enumerate()
        .map(|(i, (_, t))| {
            let shape = shapes.get(i).copied().unwrap_or(GoStringShape::None);
            arg_expr_for(shape, t, i)
        })
        .collect();
    args.join(", ")
}

fn class_arms(m: &Manifest, api: &PortApi) -> String {
    let mut arms = String::new();
    for class in m.classes.iter().filter(|_| m.language == Lang::Go) {
        let Some(port) = api.classes.iter().find(|p| p.js_name == class.name) else {
            continue;
        };
        let shapes = class.made_by.as_ref().map(|f| export_shapes(f).0);
        let _ = writeln!(
            arms,
            "        \"{}.new\" => Ok(json!(keep(port::{}::new({}){}))),",
            class.name,
            port.rust_name,
            read_args(&shapes.unwrap_or_default(), &port.constructor),
            if port.constructor.fallible { "?" } else { "" }
        );
        for method in &class.methods {
            let Some((f, mutable)) = port.methods.iter().find(|(f, _)| f.js_name == method.name)
            else {
                continue;
            };
            let mutable = if *mutable { "mut " } else { "" };
            let (shapes, ret) = export_shapes(method);
            let given = [format!("&{mutable}object"), read_args(&shapes, f)];
            let _ = writeln!(
                arms,
                "        \"{class}.{name}\" => {{\n            let (object, {args}) = kept::<port::{rust}>(name, args)?;\n            let {mutable}object = lock(&object);\n            let {out} = port::{rust}::{f}({given}){fallible};\n            Ok({ok})\n        }}",
                class = class.name,
                name = method.name,
                args = if f.params.is_empty() { "_" } else { "args" },
                rust = port.rust_name,
                out = if f.ret == "()" { "()" } else { "out" },
                f = f.rust_name,
                given = given.join(if f.params.is_empty() { "" } else { ", " }),
                fallible = if f.fallible { "?" } else { "" },
                ok = out_expr_for(ret, f),
            );
        }
    }
    if !arms.is_empty() {
        arms.push_str("        \"rust_anything.drop\" => forget(args),\n");
    }
    arms
}

const OBJECT_IMPORTS_RS: &str = "use std::any::Any;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};
";

const OBJECTS_RS: &str = r#"
/// The live values of the port's classes. Go holds only their numbers, which are never used twice.
static OBJECTS: RwLock<BTreeMap<u64, Arc<dyn Any + Send + Sync>>> = RwLock::new(BTreeMap::new());
static NEXT_OBJECT: AtomicU64 = AtomicU64::new(1);

fn keep<T: Send + 'static>(value: T) -> u64 {
    let number = NEXT_OBJECT.fetch_add(1, Ordering::Relaxed);
    let mut objects = OBJECTS.write().unwrap_or_else(PoisonError::into_inner);
    objects.insert(number, Arc::new(Mutex::new(value)));
    number
}

/// The value whose number is the first argument, and the arguments after it.
fn kept<'a, T: Send + 'static>(
    name: &str,
    args: &'a [Value],
) -> Result<(Arc<Mutex<T>>, &'a [Value]), String> {
    let number: u64 = arg(args, 0)?;
    let objects = OBJECTS.read().unwrap_or_else(PoisonError::into_inner);
    let object = objects.get(&number).cloned();
    drop(objects);
    object
        .and_then(|object| object.downcast::<Mutex<T>>().ok())
        .map(|object| (object, &args[1..]))
        .ok_or_else(|| format!("`{name}`: no live value has the number {number}"))
}

/// One call at a time on one value. After a panic the value goes on as the call left it, as in Go.
fn lock<T>(object: &Mutex<T>) -> MutexGuard<'_, T> {
    object.lock().unwrap_or_else(PoisonError::into_inner)
}

fn forget(args: &[Value]) -> Result<Value, String> {
    let number: u64 = arg(args, 0)?;
    let mut objects = OBJECTS.write().unwrap_or_else(PoisonError::into_inner);
    let object = objects.remove(&number);
    drop(objects);
    object
        .map(|_| Value::Null)
        .ok_or_else(|| format!("no live value has the number {number}"))
}
"#;

/// The arm of a function whose port changes arguments or prints: it answers
/// `{"ret", "after": [changed arguments], "error", "stdout"}` as one value, so the wrapper can
/// hand each part back to its caller.
fn effects_arm_for(param_shapes: &[GoStringShape], ret_shape: GoStringShape, f: &PortFn) -> String {
    let visible = f.visible();
    // The sink of what the port prints is the one binder past the caller's arguments.
    let sink = binder(visible.len());
    let mut next = 0;
    let binders: Vec<String> = f
        .params
        .iter()
        .map(|(n, t)| {
            if PortFn::is_stdout_sink(n, t) {
                sink.clone()
            } else {
                let name = binder(next);
                next += 1;
                name
            }
        })
        .collect();
    let mut body = String::new();
    for (i, (_, t, mutable)) in visible.iter().enumerate() {
        let shape = param_shapes.get(i).copied().unwrap_or(GoStringShape::None);
        let _ = writeln!(
            body,
            "            let {}{} = {};",
            if *mutable { "mut " } else { "" },
            binder(i),
            arg_expr_for(shape, t, i)
        );
    }
    if f.prints() {
        let _ = writeln!(body, "            let mut {sink} = String::new();");
    }
    let args: Vec<String> = binders
        .iter()
        .zip(&f.params)
        .map(|(b, (_, t))| {
            if t.trim_start().starts_with("&mut ") {
                format!("&mut {b}")
            } else {
                b.clone()
            }
        })
        .collect();
    let call = format!("port::{}({})", f.rust_name, args.join(", "));
    let call = if f.fallible {
        call
    } else {
        format!("Ok::<_, String>({call})")
    };
    let unit = f.ret.trim() == "()";
    let ok = if unit {
        "Value::Null".to_string()
    } else {
        json_of_for(ret_shape, &f.ret, "out")
    };
    let _ = writeln!(
        body,
        "            let (ret, error): (Value, Option<String>) = match {call} {{\n                \
         Ok({}) => ({ok}, None),\n                Err(e) => (Value::Null, Some(e)),\n            }};",
        if unit { "_" } else { "out" }
    );
    let after: Vec<String> = visible
        .iter()
        .enumerate()
        .filter(|(_, (_, _, m))| *m)
        .map(|(i, (_, t, _))| {
            let shape = param_shapes.get(i).copied().unwrap_or(GoStringShape::None);
            json_of_for(shape, t, &binder(i))
        })
        .collect();
    let _ = writeln!(
        body,
        "            Ok(json!({{\"ret\": ret, \"after\": [{}], \"error\": error, \"stdout\": {}}}))",
        after.join(", "),
        if f.prints() { sink.as_str() } else { "\"\"" }
    );
    format!("        \"{}\" => {{\n{body}        }}\n", f.js_name)
}

#[cfg(test)]
fn effects_arm(f: &PortFn) -> String {
    effects_arm_for(&[], GoStringShape::None, f)
}

const GO_BYTES_HELPERS: &str = r#"
/// A Go string argument as raw bytes: valid UTF-8 arrives as a JSON string and invalid UTF-8 as
/// `{"$bytes": [0..255, ...]}`.
#[allow(dead_code)]
fn go_bytes_arg(args: &[Value], i: usize) -> Result<Vec<u8>, String> {
    match args.get(i) {
        Some(Value::String(s)) => Ok(s.as_bytes().to_vec()),
        Some(Value::Object(o)) if o.len() == 1 => {
            let items = o
                .get("$bytes")
                .and_then(Value::as_array)
                .ok_or_else(|| format!("argument {i}: expected a string or $bytes marker"))?;
            items
                .iter()
                .map(|b| {
                    b.as_u64()
                        .and_then(|n| u8::try_from(n).ok())
                        .ok_or_else(|| format!("argument {i}: invalid byte in $bytes marker"))
                })
                .collect()
        }
        _ => arg(args, i),
    }
}

#[allow(dead_code)]
fn opt_go_bytes_arg(args: &[Value], i: usize) -> Result<Option<Vec<u8>>, String> {
    match args.get(i) {
        None | Some(Value::Null) => Ok(None),
        Some(_) => go_bytes_arg(args, i).map(Some),
    }
}

#[allow(dead_code)]
fn go_bytes_vec_arg(args: &[Value], i: usize) -> Result<Vec<Vec<u8>>, String> {
    match args.get(i) {
        Some(Value::Array(items)) => (0..items.len()).map(|j| go_bytes_arg(items, j)).collect(),
        _ => arg(args, i),
    }
}

#[allow(dead_code)]
fn opt_go_bytes_vec_arg(args: &[Value], i: usize) -> Result<Option<Vec<Vec<u8>>>, String> {
    match args.get(i) {
        None | Some(Value::Null) => Ok(None),
        Some(_) => go_bytes_vec_arg(args, i).map(Some),
    }
}

#[allow(dead_code)]
fn out_go_bytes(bytes: &[u8]) -> Value {
    match std::str::from_utf8(bytes) {
        Ok(s) => Value::String(s.to_owned()),
        Err(_) => json!({"$bytes": bytes}),
    }
}
"#;

pub fn lib_rs(m: &Manifest, api: &PortApi) -> String {
    let mut arms = String::new();
    for f in &api.functions {
        let (p_shapes, ret_shape) = param_shapes(m, f);
        if f.has_effects() {
            arms.push_str(&effects_arm_for(&p_shapes, ret_shape, f));
            continue;
        }
        let call = format!("port::{}({})", f.rust_name, read_args(&p_shapes, f));
        let call = if f.fallible { format!("{call}?") } else { call };
        let binding = if f.ret == "()" {
            "let () ="
        } else {
            "let out ="
        };
        let _ = writeln!(
            arms,
            "        \"{name}\" => {{\n            {binding} {call};\n            Ok({out})\n        }}",
            name = f.js_name,
            out = out_expr_for(ret_shape, f),
        );
    }
    let class_arms = class_arms(m, api);
    arms.push_str(&class_arms);
    let (object_imports, objects) = if class_arms.is_empty() {
        ("", "")
    } else {
        (OBJECT_IMPORTS_RS, OBJECTS_RS)
    };
    // With no argument to read in any arm, a plain `args` fails the gate's `clippy -D warnings`.
    let dispatch_args =
        if class_arms.is_empty() && api.functions.iter().all(|f| f.visible().is_empty()) {
            "_args"
        } else {
            "args"
        };
    let entry = if matches!(m.language, Lang::Java | Lang::Kotlin) {
        format!(
            r#"
/// `static native String call(String name, String args)` of `rustanything.{class}`.
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
#[cfg(feature = "bridge-exports")]
// SAFETY: the JNI symbol name of that method; nothing else defines it.
#[unsafe(no_mangle)]
pub extern "system" fn Java_rustanything_{mangled}_call<'local>(
    mut env: jni::JNIEnv<'local>,
    _class: jni::objects::JClass<'local>,
    name: jni::objects::JString<'local>,
    args: jni::objects::JString<'local>,
) -> jni::sys::jstring {{
    let read = |env: &mut jni::JNIEnv<'local>, s: &jni::objects::JString<'local>| -> String {{
        env.get_string(s).map(Into::into).unwrap_or_default()
    }};
    let name = read(&mut env, &name);
    let args = read(&mut env, &args);
    env.new_string(call_json(&name, &args))
        .map_or(std::ptr::null_mut(), jni::objects::JString::into_raw)
}}
"#,
            class = java_native_class(m),
            mangled = crate::codegen_java::mangle_jni_component(&java_native_class(m)),
        )
    } else {
        r#"
/// The C entry point: `char *rust_anything_call(const char *name, const char *args)`. Free the
/// answer with `rust_anything_free`.
///
/// # Safety
///
/// `name` and `args` must be NUL-terminated strings, valid for the call.
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
#[cfg(feature = "bridge-exports")]
// SAFETY: exported unmangled under a name only rust-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rust_anything_call(name: *const c_char, args: *const c_char) -> *mut c_char {
    let text = |ptr: *const c_char| -> String {
        if ptr.is_null() {
            return String::new();
        }
        // SAFETY: the caller passes NUL-terminated strings that live for the call (see above).
        unsafe { CStr::from_ptr(ptr) }.to_string_lossy().into_owned()
    };
    let answer = call_json(&text(name), &text(args));
    // A JSON text never contains NUL: serde_json escapes it as \u0000.
    CString::new(answer).map_or(std::ptr::null_mut(), CString::into_raw)
}

/// Frees an answer of `rust_anything_call`.
///
/// # Safety
///
/// `ptr` must come from `rust_anything_call` and not be freed before; NULL is ignored.
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
#[cfg(feature = "bridge-exports")]
// SAFETY: exported unmangled under a name only rust-anything defines.
#[unsafe(no_mangle)]
// SAFETY: callers uphold the contract under `# Safety`.
pub unsafe extern "C" fn rust_anything_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        // SAFETY: `ptr` was made by `CString::into_raw` in `rust_anything_call` (see above).
        drop(unsafe { CString::from_raw(ptr) });
    }
}
"#
        .to_string()
    };
    let imports = if matches!(m.language, Lang::Java | Lang::Kotlin) {
        "use serde_json::{Value, json};\n"
    } else {
        "use std::ffi::{CStr, CString, c_char};\n\nuse serde_json::{Value, json};\n"
    };
    let go_helpers = if m.language == Lang::Go {
        GO_BYTES_HELPERS
    } else {
        ""
    };
    format!(
        r#"//! The {lang} bridge for `{unit}`, generated by rust-anything from `src/port.rs`: a JSON
//! dispatcher over the port, and its entry point. Regenerate with `rust-anything refresh`.

#[cfg_attr(not(feature = "bridge-exports"), allow(unused_imports))]
{imports}{object_imports}
pub mod port;

/// Argument `i`, decoded from JSON into the port's parameter type.
#[allow(dead_code)]
fn arg<T: serde::de::DeserializeOwned>(args: &[Value], i: usize) -> Result<T, String> {{
    serde_json::from_value(args.get(i).cloned().unwrap_or(Value::Null))
        .map_err(|e| format!("argument {{i}}: {{e}}"))
}}

/// A float argument: JSON has no NaN or infinities, so they arrive as `{{"$num": "NaN"}}`.
#[allow(dead_code)]
fn num(args: &[Value], i: usize) -> Result<f64, String> {{
    match args.get(i) {{
        Some(Value::Object(o)) => match o.get("$num").and_then(Value::as_str) {{
            Some("NaN") => Ok(f64::NAN),
            Some("Infinity") => Ok(f64::INFINITY),
            Some("-Infinity") => Ok(f64::NEG_INFINITY),
            Some("-0") => Ok(-0.0),
            _ => Err(format!("argument {{i}}: not a number")),
        }},
        _ => arg(args, i),
    }}
}}

#[allow(dead_code)]
fn num_vec(args: &[Value], i: usize) -> Result<Vec<f64>, String> {{
    match args.get(i) {{
        Some(Value::Array(items)) => (0..items.len()).map(|j| num(items, j)).collect(),
        _ => arg(args, i),
    }}
}}

#[allow(dead_code)]
fn opt_num_vec(args: &[Value], i: usize) -> Result<Option<Vec<f64>>, String> {{
    match args.get(i) {{
        None | Some(Value::Null) => Ok(None),
        Some(_) => num_vec(args, i).map(Some),
    }}
}}

#[allow(dead_code)]
fn opt_num(args: &[Value], i: usize) -> Result<Option<f64>, String> {{
    match args.get(i) {{
        None | Some(Value::Null) => Ok(None),
        Some(_) => num(args, i).map(Some),
    }}
}}

#[allow(dead_code)]
fn out_num(x: f64) -> Value {{
    if x.is_nan() {{
        json!({{"$num": "NaN"}})
    }} else if x.is_infinite() {{
        json!({{"$num": if x > 0.0 {{ "Infinity" }} else {{ "-Infinity" }}}})
    }} else if x == 0.0 && x.is_sign_negative() {{
        json!({{"$num": "-0"}})
    }} else {{
        json!(x)
    }}
}}
{go_helpers}{objects}
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
fn dispatch(name: &str, {dispatch_args}: &[Value]) -> Result<Value, String> {{
    match name {{
{arms}        _ => Err(format!("no function `{{name}}`")),
    }}
}}

/// Runs `name` on the JSON array `args`; never unwinds into the caller.
#[cfg_attr(not(feature = "bridge-exports"), allow(dead_code))]
pub fn call_json(name: &str, args: &str) -> String {{
    let result = std::panic::catch_unwind(|| {{
        let args: Vec<Value> = serde_json::from_str(args).map_err(|e| e.to_string())?;
        dispatch(name, &args)
    }});
    match result {{
        Ok(Ok(value)) => json!({{"ok": value}}),
        Ok(Err(message)) => json!({{"error": message}}),
        Err(panic) => {{
            let message = panic
                .downcast_ref::<&str>()
                .map(ToString::to_string)
                .or_else(|| panic.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "panic".into());
            json!({{"panic": message}})
        }}
    }}
    .to_string()
}}
{entry}"#,
        lang = m.language.name(),
        unit = m.unit,
    )
}

pub fn cargo_toml(m: &Manifest) -> String {
    let (crate_types, extra) = match m.language {
        Lang::Java | Lang::Kotlin => ("\"cdylib\", \"rlib\"", "jni = \"0.21\"\n"),
        Lang::Go => ("\"cdylib\", \"rlib\"", ""),
        _ => ("\"cdylib\", \"staticlib\", \"rlib\"", ""),
    };
    // Ruby hashes and Java's LinkedHashMap keep insertion order; Go's encoder sorts map keys.
    // `float_roundtrip`: the default float parser can be off by one ULP.
    let serde_json = if m.language == Lang::Go {
        "serde_json = { version = \"1\", features = [\"float_roundtrip\"] }\n"
    } else {
        "serde_json = { version = \"1\", features = [\"preserve_order\", \"float_roundtrip\"] }\n"
    };
    let release = if m.language == Lang::Swift {
        "lto = true\noverflow-checks = true\n"
    } else {
        "lto = true\n"
    };
    format!(
        "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2024\"\nrust-version = \"{MIN_RUST}\"\npublish = false\n\
         description = {}\n\n\
         [lib]\ncrate-type = [{crate_types}]\n\n[features]\n# A path dependency must not export the process-global bridge symbols or own its allocator.\n# Use `default-features = false` on that dependency.\ndefault = [\"{BRIDGE_EXPORTS}\"]\n{BRIDGE_EXPORTS} = []\n\n[dependencies]\nserde = {{ version = \"1\", features = [\"derive\"] }}\n\
         {serde_json}{extra}\n[profile.release]\n{release}\n[lints.clippy]\nall = {{ level = \"warn\", priority = -1 }}\n\n[lints.rust]\nunused_lifetimes = \"warn\"\ntrivial_numeric_casts = \"warn\"\n",
        m.crate_name,
        crate::codegen::description(m)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(crate_name: &str) -> Manifest {
        Manifest {
            schema: String::new(),
            root: std::path::PathBuf::new(),
            root_written: None,
            unit: "unit".into(),
            language: Lang::Java,
            kind: crate::bridge::Kind::Ffi,
            crate_name: crate_name.into(),
            exports: Vec::new(),
            classes: Vec::new(),
            js_only: Vec::new(),
            batches: Vec::new(),
            allocator: Default::default(),
            float_tolerance: None,
            ignore_key_order: false,
            messages: false,
            no_messages: false,
            end_state: None,
            domain: Default::default(),
            proved_dependencies: Vec::new(),
        }
    }

    fn port_fn(params: Vec<(&str, &str)>, ret: &str) -> PortFn {
        PortFn {
            js_name: "test".into(),
            rust_name: "test".into(),
            params: params
                .into_iter()
                .map(|(n, t)| (n.into(), t.into()))
                .collect(),
            ret: ret.into(),
            fallible: false,
            is_async: false,
        }
    }

    #[test]
    fn test_java_native_class() {
        // Multi-part name (hyphenated and underscored)
        let m1 = manifest("text-kit-rs");
        assert_eq!(java_native_class(&m1), "TextKitRsNative");

        let m2 = manifest("my_awesome_tool");
        assert_eq!(java_native_class(&m2), "MyAwesomeToolNative");

        // Doubled underscore (or doubled hyphen)
        let m3 = manifest("foo__bar");
        assert_eq!(java_native_class(&m3), "FooBarNative");

        let m4 = manifest("double--hyphen__lib");
        assert_eq!(java_native_class(&m4), "DoubleHyphenLibNative");

        // Single part
        let m5 = manifest("simple");
        assert_eq!(java_native_class(&m5), "SimpleNative");
    }

    #[test]
    fn native_bridge_exports_are_on_by_default_and_can_be_disabled() {
        let mut m = manifest("unit-rs");
        m.language = Lang::Go;
        let cargo = cargo_toml(&m);
        let doc = cargo.parse::<toml_edit::DocumentMut>().unwrap();
        assert_eq!(
            doc["features"]["default"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(toml_edit::Value::as_str)
                .collect::<Vec<_>>(),
            [BRIDGE_EXPORTS]
        );
        assert!(doc["features"].get(BRIDGE_EXPORTS).is_some(), "{cargo}");

        let lib = lib_rs(&m, &PortApi::default());
        assert!(
            !lib.contains("#![cfg_attr(not(feature = \"bridge-exports\")"),
            "{lib}"
        );
        assert!(
            lib.contains(
                "#[cfg_attr(not(feature = \"bridge-exports\"), allow(unused_imports))]\nuse "
            ),
            "{lib}"
        );
        assert!(
            lib.contains(
                "pub mod port;\n\n/// Argument `i`, decoded from JSON into the port's parameter type.\n#[allow(dead_code)]"
            ),
            "{lib}"
        );
        for symbol in ["rust_anything_call", "rust_anything_free"] {
            let at = lib.find(&format!("fn {symbol}")).unwrap();
            assert!(
                lib[..at].ends_with(
                    "#[cfg(feature = \"bridge-exports\")]\n// SAFETY: exported unmangled under a name only rust-anything defines.\n#[unsafe(no_mangle)]\n// SAFETY: callers uphold the contract under `# Safety`.\npub unsafe extern \"C\" "
                ),
                "{symbol}: {lib}"
            );
        }
    }

    #[test]
    fn test_arg_expr() {
        let f = port_fn(
            vec![
                ("a", "f64"),
                ("b", "Option<f64>"),
                ("c", "Vec<f64>"),
                ("d", "Option<Vec<f64>>"),
                ("e", "String"),
                ("f", "i32"),
            ],
            "()",
        );

        let expr = |i: usize| arg_expr(&f.params[i].1, i);
        assert_eq!(expr(0), "num(args, 0)?");
        assert_eq!(expr(1), "opt_num(args, 1)?");
        assert_eq!(expr(2), "num_vec(args, 2)?");
        assert_eq!(expr(3), "opt_num_vec(args, 3)?");
        assert_eq!(expr(4), "arg(args, 4)?");
        assert_eq!(expr(5), "arg(args, 5)?");
    }

    #[test]
    fn test_out_expr() {
        let f_f64 = port_fn(vec![], "f64");
        assert_eq!(out_expr(&f_f64), "out_num(out)");

        let f_opt_f64 = port_fn(vec![], "Option<f64>");
        assert_eq!(out_expr(&f_opt_f64), "out.map_or(Value::Null, out_num)");

        let f_vec_f64 = port_fn(vec![], "Vec<f64>");
        assert_eq!(
            out_expr(&f_vec_f64),
            "Value::Array(out.into_iter().map(out_num).collect())"
        );

        let f_unit = port_fn(vec![], "()");
        assert_eq!(out_expr(&f_unit), "Value::Null");

        let f_string = port_fn(vec![], "String");
        assert_eq!(
            out_expr(&f_string),
            "serde_json::to_value(out).map_err(|e| e.to_string())?"
        );

        let f_custom = port_fn(vec![], "MyStruct");
        assert_eq!(
            out_expr(&f_custom),
            "serde_json::to_value(out).map_err(|e| e.to_string())?"
        );

        let f_opt_vec = port_fn(vec![], "Option<Vec<f64>>");
        assert!(out_expr(&f_opt_vec).contains("out_num"));
    }

    #[test]
    fn dispatch_marks_its_arguments_unused_only_when_no_function_reads_one() {
        // #2921: `args` that no arm reads fails the gate's `clippy -D warnings`.
        let lib = |functions: Vec<PortFn>| {
            let api = PortApi {
                functions,
                ..Default::default()
            };
            lib_rs(&manifest("unit-rs"), &api)
        };
        let unused = "fn dispatch(name: &str, _args: &[Value])";
        let used = "fn dispatch(name: &str, args: &[Value])";
        let plain = || port_fn(vec![], "i64");
        // The text a port prints is no argument of its caller.
        let prints = || port_fn(vec![("stdout", "&mut String")], "()");
        assert!(lib(vec![plain()]).contains(unused));
        assert!(lib(vec![plain(), prints()]).contains(unused));
        assert!(lib(vec![plain(), port_fn(vec![("a", "i64")], "i64")]).contains(used));
        let both = vec![("a", "i64"), ("stdout", "&mut String")];
        assert!(lib(vec![port_fn(both, "()")]).contains(used));
    }

    #[test]
    fn effects_arm_reads_each_argument_by_its_own_type_and_keeps_nan() {
        let f = port_fn(
            vec![
                ("stdout", "&mut String"),
                ("xs", "&mut Vec<f64>"),
                ("k", "Option<f64>"),
                ("o", "&mut Option<f64>"),
            ],
            "Option<Vec<f64>>",
        );
        let arm = effects_arm(&f);
        assert!(
            arm.contains(&format!("let mut {} = num_vec(args, 0)?;", binder(0))),
            "{arm}"
        );
        assert!(
            arm.contains(&format!("let {} = opt_num(args, 1)?;", binder(1))),
            "{arm}"
        );
        assert!(
            arm.contains(&format!("let mut {} = opt_num(args, 2)?;", binder(2))),
            "{arm}"
        );
        assert!(!arm.contains("serde_json::to_value"), "{arm}");
    }

    fn go_class(port: &str) -> String {
        let mut go = manifest("store-rs");
        go.language = Lang::Go;
        go.classes = crate::lang::go::file_exports(
            "store.go",
            "package store\ntype Store struct { n int }\nfunc NewStore(name string) (*Store, error) { return &Store{}, nil }\nfunc (s *Store) Put(key string, n int) error { return nil }\nfunc (s *Store) Len() int { return s.n }\nfunc (s *Store) Keys() []string { return nil }\nfunc (s *Store) Mean() float64 { return 0 }\n",
            &[],
        )
        .1;
        let mut api = crate::codegen::parse_port(port);
        crate::bridge::match_export_names(&go, &mut api);
        lib_rs(&go, &api)
    }

    #[test]
    fn a_go_class_is_made_called_and_dropped_by_number() {
        let lib = go_class(
            "/// Port of class `Store`.\npub struct Store {}\n\nimpl Store {\n\
             \x20   pub fn new(name: Vec<u8>) -> Result<Self, String> {\n    }\n\n\
             \x20   pub fn put(&mut self, key: String, n: i64) -> Result<(), String> {\n    }\n\n\
             \x20   pub fn len(&self) -> i64 {\n    }\n\n\
             \x20   pub fn keys(&self) -> Result<Vec<Vec<u8>>, String> {\n    }\n\n\
             \x20   pub fn mean(&self) -> f64 {\n    }\n\n\
             \x20   pub fn helper(&self) -> i64 {\n    }\n}\n",
        );
        for arm in [
            "        \"Store.new\" => Ok(json!(keep(port::Store::new(go_bytes_arg(args, 0)?)?))),\n",
            "        \"Store.Put\" => {\n            let (object, args) = kept::<port::Store>(name, args)?;\n            let mut object = lock(&object);\n            let () = port::Store::put(&mut object, arg(args, 0)?, arg(args, 1)?)?;\n            Ok(Value::Null)\n        }\n",
            "        \"Store.Len\" => {\n            let (object, _) = kept::<port::Store>(name, args)?;\n            let object = lock(&object);\n            let out = port::Store::len(&object);\n            Ok(serde_json::to_value(out).map_err(|e| e.to_string())?)\n        }\n",
            "            Ok(Value::Array(out.iter().map(Vec::as_slice).map(out_go_bytes).collect()))\n",
            "            let out = port::Store::mean(&object);\n            Ok(out_num(out))\n",
            "        \"rust_anything.drop\" => forget(args),\n",
        ] {
            assert!(lib.contains(arm), "{arm}\n{lib}");
        }
        assert!(!lib.contains("helper"), "{lib}");
        assert!(lib.contains("static OBJECTS: RwLock<"), "{lib}");
        assert!(
            lib.contains("fn dispatch(name: &str, args: &[Value])"),
            "{lib}"
        );
    }

    #[test]
    fn a_unit_without_a_class_has_no_object_table() {
        let mut go = manifest("unit-rs");
        go.language = Lang::Go;
        let lib = lib_rs(&go, &PortApi::default());
        assert!(!lib.contains("OBJECTS"), "{lib}");
        assert!(!lib.contains("rust_anything.drop"), "{lib}");
    }

    #[test]
    fn an_argument_binder_never_takes_the_ports_own_parameter_name() {
        // Family of #1775: the binder used to be the port's parameter name. A port parameter
        // named `args` hid the dispatcher's argument slice for every argument read after it, and
        // one named `arg` (or `num`) hid the helper that reads it, so the crate did not compile:
        // `let mut args = arg(args, 0)?; let sep = arg(args, 1)?;` passed the first argument
        // where the list was expected.
        for taken in ["args", "arg", "num", "out", "stdout"] {
            let f = port_fn(
                vec![(taken, "&mut Vec<String>"), ("sep", "String")],
                "String",
            );
            let arm = effects_arm(&f);
            for (name, _) in &f.params {
                assert!(
                    !arm.contains(&format!("let {name} = ")),
                    "`{name}` is a binder again: {arm}"
                );
                assert!(
                    !arm.contains(&format!("let mut {name} = ")),
                    "`{name}` is a binder again: {arm}"
                );
            }
            assert!(
                arm.contains(&format!("let mut {} = arg(args, 0)?;", binder(0))),
                "{arm}"
            );
            assert!(
                arm.contains(&format!("let {} = arg(args, 1)?;", binder(1))),
                "{arm}"
            );
            assert!(
                arm.contains(&format!("port::test(&mut {}, {})", binder(0), binder(1))),
                "{arm}"
            );
        }
    }

    #[test]
    fn go_json_dispatcher_supports_byte_exact_vec_u8_only_for_go_string_types() {
        let mut go = manifest("bytes-rs");
        go.language = Lang::Go;
        go.exports = crate::lang::go::exports(
            "bytes.go",
            "package bytes\n\
             func Test(s string, xs []string) string { return s }\n\
             func Opt(s string, xs []string) []string { return xs }\n\
             func FixedBytes(b [2]byte) [2]byte { return b }\n",
        );
        let api = PortApi {
            functions: vec![
                PortFn {
                    js_name: "Test".into(),
                    rust_name: "test".into(),
                    params: vec![
                        ("s".into(), "Vec<u8>".into()),
                        ("xs".into(), "Vec<Vec<u8>>".into()),
                    ],
                    ret: "Vec<u8>".into(),
                    fallible: false,
                    is_async: false,
                },
                PortFn {
                    js_name: "Opt".into(),
                    rust_name: "opt".into(),
                    params: vec![
                        ("s".into(), "Option<Vec<u8>>".into()),
                        ("xs".into(), "Option<Vec<Vec<u8>>>".into()),
                    ],
                    ret: "Option<Vec<Vec<u8>>>".into(),
                    fallible: true,
                    is_async: false,
                },
                // Negative control: `[2]byte` is a fixed byte array, NOT a Go string; using
                // `Vec<u8>` in the port must stay on plain JSON array serialization.
                PortFn {
                    js_name: "FixedBytes".into(),
                    rust_name: "fixed_bytes".into(),
                    params: vec![("b".into(), "Vec<u8>".into())],
                    ret: "Vec<u8>".into(),
                    fallible: true,
                    is_async: false,
                },
            ],
            ..Default::default()
        };
        let lib = lib_rs(&go, &api);
        assert!(lib.contains("fn go_bytes_arg("), "{lib}");
        assert!(lib.contains("fn out_go_bytes("), "{lib}");
        assert!(
            lib.contains("port::test(go_bytes_arg(args, 0)?, go_bytes_vec_arg(args, 1)?)"),
            "{lib}"
        );
        assert!(lib.contains("Ok(out_go_bytes(&out))"), "{lib}");
        assert!(
            lib.contains("port::opt(opt_go_bytes_arg(args, 0)?, opt_go_bytes_vec_arg(args, 1)?)?"),
            "{lib}"
        );
        assert!(
            lib.contains("out.as_ref().map_or(Value::Null, |v| Value::Array(v.iter().map(Vec::as_slice).map(out_go_bytes).collect()))"),
            "{lib}"
        );
        let fixed_arm = &lib[lib.find("\"FixedBytes\"").unwrap()..];
        let fixed_arm = &fixed_arm[..fixed_arm.find("        _ =>").unwrap()];
        assert!(
            fixed_arm.contains("port::fixed_bytes(arg(args, 0)?)?"),
            "{fixed_arm}"
        );
        assert!(
            fixed_arm.contains("serde_json::to_value(out).map_err(|e| e.to_string())?"),
            "{fixed_arm}"
        );
        assert!(!fixed_arm.contains("go_bytes"), "{fixed_arm}");

        // Non-Go crates must not emit unused Go byte-string helpers.
        let java = lib_rs(&manifest("java-rs"), &PortApi::default());
        assert!(!java.contains("fn go_bytes_arg("), "{java}");
    }
}
