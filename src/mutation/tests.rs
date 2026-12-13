use super::*;
use crate::bridge;
use serde_json::json;

#[test]
fn changes_one_expression_at_a_time_in_source_order() {
    let src = r#"
// Π is a multibyte character. Ignore comments like x != y.
fn compute(a: f64, b: f64) -> bool {
    println!("a + b");
    a + b <= b && a != b
}
#[cfg(test)] mod tests { fn dummy() -> bool { true } }
#[test] fn test() { let _ = 1 - 2; }
"#;
    let changes = edits::plan(src, 64, &[]).unwrap();
    assert_eq!(changes.len(), 4);
    for (change, expected) in changes.iter().zip([
        "a - b <= b && a != b",
        "a + b < b && a != b",
        "a + b <= b || a != b",
        "a + b <= b && a == b",
    ]) {
        assert_eq!(
            change.apply(src),
            src.replace("a + b <= b && a != b", expected)
        );
    }
    let bounded = edits::plan(src, 1, &[]).unwrap();
    assert_eq!(bounded.len(), 1);
    assert_eq!(bounded[0].apply(src), changes[0].apply(src));
    assert!(edits::plan(src, 0, &[]).is_err());
    assert!(edits::plan(src, 65, &[]).is_err());
    assert!(edits::plan("fn f() { /* a + b */ }", 1, &[]).is_err());
}

#[test]
fn wrappers_have_swapped_arguments_without_changing_the_real_dependency() {
    let src = "fn f(x:f64,y:f64)->f64 { dep::calc(x, y) }";
    let changes = edits::plan(src, 8, &[]).unwrap();
    assert_eq!(changes.len(), 1);
    assert_eq!(
        changes[0].apply(src),
        src.replace("calc(x, y)", "calc(y, x)")
    );
}

#[test]
fn incomplete_replays_and_panics_never_count_as_detections() {
    let replay = |actual: Value| harness::DiffOutcome {
        total: 2,
        passed: 1,
        failed: 1,
        mismatches: vec![json!({"actual": actual})],
        ..Default::default()
    };
    assert_eq!(
        classify(replay(json!({"ok":false})), 2).unwrap(),
        (Status::Detected, 1)
    );
    for actual in [
        json!({"error":"Rust panic: bad"}),
        json!([{"ok": 1}, {"error":"bad"}]),
        json!({"missing":true}),
    ] {
        assert!(classify(replay(actual), 2).is_err());
    }
    let mut missing = replay(json!({"ok":0}));
    missing.missing.push("calc".into());
    assert!(classify(missing, 2).is_err());
    assert!(classify(replay(json!({"ok":0})), 3).is_err());
    let mut skipped = replay(json!({"ok":0}));
    skipped.not_rerun = 1;
    assert!(classify(skipped, 2).is_err());
    assert!(classify(harness::DiffOutcome::default(), 0).is_err());
}

#[test]
fn a_pending_restore_is_left_for_the_command_that_recovers_recordings() {
    let scratch = stage::scratch(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    let dir = scratch.path();
    let restore = dir.join(".rust-anything/fuzz-restore");
    fs::create_dir_all(&restore).unwrap();
    fs::write(dir.join("cases.jsonl"), "temporary").unwrap();
    let error = run(dir, 2, &[]).unwrap_err();
    assert!(error.to_string().contains("recover"));
    assert_eq!(
        fs::read_to_string(dir.join("cases.jsonl")).unwrap(),
        "temporary"
    );
    assert!(restore.is_dir());
}

#[test]
fn reviewed_variants_must_be_distinct_and_within_the_limit() {
    let scratch = stage::scratch(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    let variant = scratch.path().join("wrong.rs");
    fs::write(&variant, "wrong").unwrap();
    assert!(edits::plan("wrong", 8, std::slice::from_ref(&variant)).is_err());
    let repeated = [variant.clone(), variant];
    assert!(edits::plan("correct", 8, &repeated).is_err());
    assert!(edits::plan("correct", 1, &repeated).is_err());
}

#[test]
fn a_local_dependency_uses_a_private_copy_even_with_a_transitive_path() {
    let scratch = stage::scratch(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    let root = scratch.path();
    let src = root.join("unit");
    let dest = root.join("staged");
    for name in ["unit", "helper", "leaf", "staged"] {
        fs::create_dir(root.join(name)).unwrap();
    }
    fs::write(
        src.join("Cargo.toml"),
        "[dependencies]\nhelper = {path = '../helper'}",
    )
    .unwrap();
    fs::write(
        root.join("helper/Cargo.toml"),
        "[build-dependencies.leaf]\npath = '../leaf'",
    )
    .unwrap();
    fs::write(root.join("leaf/Cargo.toml"), "[package]\nname = 'leaf'").unwrap();
    let copied = stage::prepare(&src, &dest).unwrap();
    let dep = |directory: &Path, group: &str, name: &str| {
        let doc = fs::read_to_string(directory.join("Cargo.toml"))
            .unwrap()
            .parse::<toml_edit::DocumentMut>()
            .unwrap();
        PathBuf::from(doc[group][name]["path"].as_str().unwrap())
    };
    let helper = dep(&copied, "dependencies", "helper");
    let leaf = dep(&helper, "build-dependencies", "leaf");
    assert!(helper.starts_with(&dest) && leaf.starts_with(&dest));
    assert!(leaf.join("Cargo.toml").is_file());
    assert!(
        fs::read_to_string(root.join("helper/Cargo.toml"))
            .unwrap()
            .contains("../leaf")
    );
}

#[cfg(unix)]
#[test]
fn refuses_linked_sources_before_building() {
    let scratch = stage::scratch(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    let root = scratch.path();
    let src = root.join("unit");
    let dest = root.join("staged");
    fs::create_dir_all(src.join("src")).unwrap();
    fs::create_dir(&dest).unwrap();
    fs::write(root.join("real.rs"), "unchanged").unwrap();
    std::os::unix::fs::symlink(root.join("real.rs"), src.join("src/port.rs")).unwrap();
    assert!(stage::prepare(&src, &dest).is_err());
    assert_eq!(
        fs::read_to_string(root.join("real.rs")).unwrap(),
        "unchanged"
    );
}

#[test]
#[ignore = "builds and replays real native libraries with Cargo and Node"]
fn real_napi_trials_are_independent() {
    let scratch = stage::scratch(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    let root = scratch.path();
    let dir = root.join("rust/unit");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("package.json"),
        r#"{"name":"mutation-test","type":"module"}"#,
    )
    .unwrap();
    fs::write(
        root.join("src/calc.ts"),
        "export function sum(a: number, b: number): number { return a + b }\n",
    )
    .unwrap();
    bridge::bridge(&bridge::Options {
        root,
        unit: "src/calc.ts",
        kind: Some(Kind::Napi),
        out: Some(dir.clone()),
        name: None,
        force: false,
        keep: vec![],
        lang: None,
        batch: vec![],
        as_json: vec![],
        allocator: Default::default(),
    })
    .unwrap();
    let inputs = root.join("inputs.jsonl");
    fs::write(&inputs, "{\"fn\":\"sum\",\"args\":[2,3]}\n").unwrap();
    harness::record(&harness::RecordOptions {
        crate_dir: &dir,
        count: 1,
        inputs: Some(&inputs),
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();

    let helper = root.join("rust/helper");
    fs::create_dir_all(helper.join("src")).unwrap();
    fs::write(
        helper.join("Cargo.toml"),
        "[package]\nname='helper'\nversion='0.1.0'\nedition='2024'\n",
    )
    .unwrap();
    fs::write(
        helper.join("src/lib.rs"),
        "pub fn sum(a:f64,b:f64)->f64 { a + b }",
    )
    .unwrap();
    let cargo = dir.join("Cargo.toml");
    let text = fs::read_to_string(&cargo)
        .unwrap()
        .replace("lto = true", "lto = false\nopt-level = 0");
    fs::write(
        &cargo,
        format!("{text}\n[dependencies.helper]\npath = '../helper'\n"),
    )
    .unwrap();
    fs::create_dir_all(dir.join("fixtures")).unwrap();
    fs::write(dir.join("fixtures/required.txt"), "fixture").unwrap();
    let src = r#"const _: &str = include_str!("../fixtures/required.txt");
pub fn sum(a:f64,b:f64) -> Result<f64,String> {
    Ok(if a > b { helper::sum(a,b) } else { a+b })
}
"#;
    fs::write(dir.join("src/port.rs"), src).unwrap();
    let artifact = dir.join(format!("{}.node", Manifest::load(&dir).unwrap().lib_name()));
    fs::write(&artifact, "stale native library").unwrap();
    let original = state::evidence_id(&dir).unwrap();
    let mut replacements = edits::plan(src, 8, &[])
        .unwrap()
        .iter()
        .map(|edit| edit.apply(src))
        .collect::<Vec<_>>();
    replacements.push(src.replace("a+b", "panic!(\"secret\")"));
    replacements.push(src.replace("a+b", "no_such_symbol"));
    let variants = replacements
        .iter()
        .enumerate()
        .map(|(i, code)| {
            let file = root.join(format!("secret-{i}.rs"));
            fs::write(&file, code).unwrap();
            file
        })
        .collect::<Vec<_>>();
    let result = run(&dir, 8, &variants).unwrap();
    assert_eq!(
        (
            result.detected,
            result.surviving,
            result.invalid,
            result.inconclusive
        ),
        (1, 2, 1, 1),
        "{result:?}"
    );
    assert!(!result.passed);
    assert!(!serde_json::to_string(&result).unwrap().contains("secret"));
    assert_eq!(original, state::evidence_id(&dir).unwrap());
    assert_eq!(fs::read(&artifact).unwrap(), b"stale native library");
    assert!(!helper.join("Cargo.lock").exists());
    assert!(!dir.join("target").exists());

    // Stop at the baseline, even though one generated edit would correct it.
    fs::write(dir.join("src/port.rs"), src.replace("a+b", "a-b")).unwrap();
    let error = run(&dir, 8, &[]).unwrap_err();
    assert!(error.to_string().contains("baseline differs"), "{error:#}");
}
