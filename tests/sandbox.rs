//! `record --sandbox`, `app record --sandbox` and `fuzz --sandbox`: the original runs with no
//! network and a read-only source tree. Each test records the same original with and without the flag; it is
//! skipped where the sandbox tool (bubblewrap on Linux, sandbox-exec on macOS) cannot run.

mod common;

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Output;

fn sandbox_runs() -> bool {
    match rust_anything::process::sandbox_ready() {
        Ok(_) => true,
        Err(why) => {
            let required = cfg!(target_os = "linux")
                && std::env::var("RUST_ANYTHING_REQUIRE").is_ok_and(|list| {
                    list.split(',')
                        .any(|runtime| runtime.trim().eq_ignore_ascii_case("bubblewrap"))
                });
            assert!(
                !required,
                "bubblewrap is required in this CI job but cannot run: {why}"
            );
            eprintln!("skipped: no sandbox here ({why})");
            false
        }
    }
}

fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "rust-anything-sandbox-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    root.canonicalize().unwrap()
}

fn cli(args: &[&std::ffi::OsStr]) -> Output {
    common::cli().args(args).output().unwrap()
}

fn ok(out: Output) -> String {
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{text}");
    text
}

const PROBE_PY: &str = r#"import os
import socket


def ping(port: int) -> str:
    socket.create_connection(("127.0.0.1", port), timeout=5).close()
    return "connected"


def touch(name: str) -> str:
    with open(os.path.join(os.path.dirname(__file__), name), "w") as f:
        f.write("x")
    return "wrote"
"#;

/// What `cases.jsonl` holds for `function`: its `ok` value, or `error: ...`.
fn outcome(crate_dir: &Path, function: &str) -> String {
    let text = std::fs::read_to_string(crate_dir.join("cases.jsonl")).unwrap();
    let case: serde_json::Value = text
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .find(|c| c["fn"] == function)
        .unwrap_or_else(|| panic!("no case for {function} in {text}"));
    match case.get("error") {
        Some(e) => format!("error: {e}"),
        None => case["ok"].as_str().unwrap_or_default().to_string(),
    }
}

#[test]
fn a_sandboxed_unit_recording_has_no_network_and_cannot_write_the_source() {
    if !common::have("python3") || !sandbox_runs() {
        return;
    }
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let root = project(
        "unit",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"probe\"\nversion = \"0.1.0\"\n",
            ),
            ("probe.py", PROBE_PY),
        ],
    );
    let inputs = root.join("inputs.jsonl");
    std::fs::write(
        &inputs,
        format!(
            "{{\"fn\": \"ping\", \"args\": [{port}]}}\n{{\"fn\": \"touch\", \"args\": [\"marker.txt\"]}}\n"
        ),
    )
    .unwrap();
    let crate_dir = root.join("port");
    ok(cli(&[
        "bridge".as_ref(),
        root.as_os_str(),
        "probe.py".as_ref(),
        "--out".as_ref(),
        crate_dir.as_os_str(),
    ]));
    let record = |sandbox: bool| {
        let mut args: Vec<&std::ffi::OsStr> = vec![
            "record".as_ref(),
            crate_dir.as_os_str(),
            "--count".as_ref(),
            "0".as_ref(),
            "--inputs".as_ref(),
            inputs.as_os_str(),
        ];
        if sandbox {
            args.push("--sandbox".as_ref());
        }
        ok(cli(&args))
    };

    record(false);
    assert_eq!(outcome(&crate_dir, "ping"), "connected");
    assert_eq!(outcome(&crate_dir, "touch"), "wrote");
    assert!(root.join("marker.txt").is_file());
    std::fs::remove_file(root.join("marker.txt")).unwrap();

    record(true);
    let ping = outcome(&crate_dir, "ping");
    let touch = outcome(&crate_dir, "touch");
    let wrote = root.join("marker.txt").exists();
    drop(listener);
    std::fs::remove_dir_all(&root).unwrap();
    assert!(ping.starts_with("error:"), "{ping}");
    assert!(touch.starts_with("error:"), "{touch}");
    assert!(!wrote, "the sandboxed original wrote into the source tree");
}

const TOUCH_PY: &str = r#"import os


def touch(n: int) -> int:
    try:
        with open(os.path.join(os.path.dirname(__file__), "marker.txt"), "w") as f:
            f.write("x")
    except OSError:
        pass
    return n
"#;

#[test]
fn a_sandboxed_fuzz_run_cannot_write_the_source() {
    if !common::have("python3") || !sandbox_runs() {
        return;
    }
    let root = project(
        "fuzz",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"probe\"\nversion = \"0.1.0\"\n",
            ),
            ("probe.py", TOUCH_PY),
        ],
    );
    let crate_dir = root.join("port");
    ok(cli(&[
        "bridge".as_ref(),
        root.as_os_str(),
        "probe.py".as_ref(),
        "--out".as_ref(),
        crate_dir.as_os_str(),
    ]));
    // A pure-Python stand-in for the built package, so the port side needs no build.
    let lib = rust_anything::bridge::Manifest::load(&crate_dir)
        .unwrap()
        .lib_name();
    let package = crate_dir.join("python").join(&lib);
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), "def touch(n):\n    return n\n").unwrap();
    common::mark_built(&crate_dir);
    let fuzz = |sandbox: bool| {
        let mut args: Vec<&std::ffi::OsStr> = vec![
            "fuzz".as_ref(),
            crate_dir.as_os_str(),
            "--seed".as_ref(),
            "1".as_ref(),
            "--cases".as_ref(),
            "3".as_ref(),
        ];
        if sandbox {
            args.push("--sandbox".as_ref());
        }
        ok(cli(&args))
    };

    fuzz(false);
    assert!(root.join("marker.txt").is_file());
    std::fs::remove_file(root.join("marker.txt")).unwrap();

    fuzz(true);
    let wrote = root.join("marker.txt").exists();
    std::fs::remove_dir_all(&root).unwrap();
    assert!(!wrote, "the sandboxed original wrote into the source tree");
}

const PROBE_CLI: &str = r#"import os
import socket
import sys

try:
    if sys.argv[1] == "ping":
        socket.create_connection(("127.0.0.1", int(sys.argv[2])), timeout=5).close()
    else:
        with open(os.path.join(os.path.dirname(__file__), "marker.txt"), "w") as f:
            f.write("x")
    print("done")
except OSError:
    print("blocked")
"#;

#[test]
fn a_sandboxed_app_recording_has_no_network_and_cannot_write_the_source() {
    if !common::have("python3") || !sandbox_runs() {
        return;
    }
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let root = project("app", &[("probe.py", PROBE_CLI)]);
    let inputs = root.join("inputs.jsonl");
    std::fs::write(
        &inputs,
        format!(
            "{{\"name\": \"ping\", \"args\": [\"ping\", \"{port}\"]}}\n{{\"name\": \"touch\", \"args\": [\"touch\"]}}\n"
        ),
    )
    .unwrap();
    let record = |sandbox: bool| {
        let mut args: Vec<&std::ffi::OsStr> = vec![
            "app".as_ref(),
            "record".as_ref(),
            root.as_os_str(),
            "--no-traps".as_ref(),
            "--inputs".as_ref(),
            inputs.as_os_str(),
        ];
        if sandbox {
            args.push("--sandbox".as_ref());
        }
        args.extend(["--", "python3", "probe.py"].map(std::ffi::OsStr::new));
        ok(cli(&args))
    };
    let stdout = |name: &str| {
        std::fs::read_to_string(root.join(format!("rust/app-cases/{name}.stdout"))).unwrap()
    };

    record(false);
    assert_eq!(stdout("ping"), "done\n");
    assert_eq!(stdout("touch"), "done\n");
    assert!(root.join("marker.txt").is_file());
    std::fs::remove_file(root.join("marker.txt")).unwrap();

    record(true);
    let ping = stdout("ping");
    let touch = stdout("touch");
    let wrote = root.join("marker.txt").exists();
    drop(listener);
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(ping, "blocked\n");
    assert_eq!(touch, "blocked\n");
    assert!(!wrote, "the sandboxed original wrote into the source tree");
}

#[test]
fn a_sandboxed_server_still_answers_on_loopback_or_says_why_not() {
    if !common::have("python3") || !sandbox_runs() {
        return;
    }
    let server = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/http/python/server.py"),
    )
    .unwrap();
    let readme = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/http/python/README.md"),
    )
    .unwrap();
    let root = project("http", &[("server.py", &server), ("README.md", &readme)]);
    let out = cli(&[
        "app".as_ref(),
        "record".as_ref(),
        root.as_os_str(),
        "--http".as_ref(),
        "--no-traps".as_ref(),
        "--sandbox".as_ref(),
        "--".as_ref(),
        "python3".as_ref(),
        "server.py".as_ref(),
    ]);
    let hello =
        std::fs::read_to_string(root.join("rust/app-cases/http/example-001-get-hello.body"));
    std::fs::remove_dir_all(&root).unwrap();
    if cfg!(target_os = "linux") {
        let text = String::from_utf8_lossy(&out.stderr);
        assert!(!out.status.success());
        assert!(
            text.contains("--sandbox") && text.contains("loopback"),
            "{text}"
        );
    } else {
        ok(out);
        assert_eq!(hello.unwrap(), r#"{"message":"hello"}"#);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn linux_memory_limit_is_enforced() {
    if std::env::var("RUST_ANYTHING_SANDBOX_MEMORY_MB").as_deref() != Ok("64") {
        eprintln!("skipped: set RUST_ANYTHING_SANDBOX_MEMORY_MB=64 to run the memory-limit probe");
        return;
    }
    if !common::have("python3") || !sandbox_runs() {
        return;
    }

    let root = project("memory", &[("probe.py", "")]);
    let sandbox = rust_anything::process::Sandbox {
        read_only: &root,
        scratch: &root,
        writable: &[],
        loopback: false,
    };
    let script = "try:\n data = bytearray(128 * 1024 * 1024)\n for i in range(0, len(data), 4096): data[i] = 1\nexcept MemoryError:\n raise SystemExit(42)\nraise SystemExit(0)";
    let mut command = std::process::Command::new("python3");
    command.args(["-c", script]);
    let mut command = sandbox.wrap(&command, true).unwrap();
    let output =
        rust_anything::process::output(&mut command, std::time::Duration::from_secs(30)).unwrap();
    std::fs::remove_dir_all(&root).unwrap();

    assert_eq!(
        output.status.code(),
        Some(42),
        "expected the sandbox memory limit to reject a 128 MiB allocation; status: {}, stderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn diff_can_replay_a_python_port_with_the_recording_sandbox() {
    if !common::have("python3") || !sandbox_runs() {
        return;
    }
    let root = project(
        "diff",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"probe\"\nversion = \"0.1.0\"\n",
            ),
            ("probe.py", TOUCH_PY),
        ],
    );
    let dir = root.join("port");
    ok(cli(&[
        "bridge".as_ref(),
        root.as_os_str(),
        "probe.py".as_ref(),
        "--out".as_ref(),
        dir.as_os_str(),
    ]));
    let inputs = root.join("inputs.jsonl");
    std::fs::write(&inputs, "{\"fn\":\"touch\",\"args\":[7]}\n").unwrap();
    ok(cli(&[
        "record".as_ref(),
        dir.as_os_str(),
        "--count".as_ref(),
        "0".as_ref(),
        "--inputs".as_ref(),
        inputs.as_os_str(),
        "--sandbox".as_ref(),
    ]));
    let lib = rust_anything::bridge::Manifest::load(&dir)
        .unwrap()
        .lib_name();
    let package = dir.join("python").join(lib);
    std::fs::create_dir_all(&package).unwrap();
    std::fs::write(package.join("__init__.py"), TOUCH_PY).unwrap();
    common::mark_built(&dir);
    let marker = package.join("marker.txt");
    let plain = cli(&["diff".as_ref(), dir.as_os_str()]);
    ok(plain);
    assert!(marker.is_file());
    std::fs::remove_file(&marker).unwrap();
    let saved = |name: &str| -> serde_json::Value {
        let text = std::fs::read_to_string(dir.join(".rust-anything").join(name)).unwrap();
        serde_json::from_str(&text).unwrap()
    };
    let default_id = saved("last-diff.json")["replay_id"].clone();
    assert!(default_id.is_string());
    let history = dir.join(".rust-anything/diff-history.jsonl");
    std::fs::remove_file(&history).unwrap();
    let said = ok(cli(&[
        "diff".as_ref(),
        dir.as_os_str(),
        "--sandbox".as_ref(),
    ]));
    assert!(
        said.contains("comparison loosened: port run inside the limits of `record --sandbox`"),
        "{said}"
    );
    assert!(!marker.exists());
    let sandboxed = saved("last-diff.json");
    assert!(sandboxed["replay_id"].is_null());
    assert!(sandboxed["notes"].to_string().contains("record --sandbox"));
    assert_eq!(sandboxed["uses_default_receipt"], true);
    assert_eq!(saved("last-default-diff.json")["replay_id"], default_id);
    assert!(!history.exists());
    let _ = std::fs::remove_dir_all(root);
}

const GATE_PING_PY: &str = r#"import socket


def ping(port: int) -> str:
    try:
        socket.create_connection(("127.0.0.1", port), timeout=5).close()
        return "connected"
    except OSError:
        return "blocked"
"#;

const GATE_PING_RS: &str = r#"pub fn ping(port: i64) -> Result<String, String> {
    let Ok(port) = u16::try_from(port) else {
        return Ok("blocked".into());
    };
    if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
        Ok("connected".into())
    } else {
        Ok("blocked".into())
    }
}
"#;

#[test]
fn gate_can_replay_a_python_port_with_the_recording_sandbox() {
    if !common::have("python3") || !sandbox_runs() {
        return;
    }
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let root = project(
        "gate",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"probe\"\nversion = \"0.1.0\"\n",
            ),
            ("probe.py", GATE_PING_PY),
        ],
    );
    let dir = root.join("port");
    ok(cli(&[
        "bridge".as_ref(),
        root.as_os_str(),
        "probe.py".as_ref(),
        "--out".as_ref(),
        dir.as_os_str(),
    ]));
    let inputs = root.join("inputs.jsonl");
    std::fs::write(&inputs, format!("{{\"fn\":\"ping\",\"args\":[{port}]}}\n")).unwrap();
    ok(cli(&[
        "record".as_ref(),
        dir.as_os_str(),
        "--count".as_ref(),
        "0".as_ref(),
        "--inputs".as_ref(),
        inputs.as_os_str(),
        "--sandbox".as_ref(),
    ]));
    std::fs::write(dir.join("src/port.rs"), GATE_PING_RS).unwrap();
    ok(cli(&["refresh".as_ref(), dir.as_os_str()]));
    ok(cli(&["build".as_ref(), dir.as_os_str()]));

    let plain = cli(&[
        "gate".as_ref(),
        dir.as_os_str(),
        "--held-out-cases".as_ref(),
        "0".as_ref(),
    ]);
    let plain_text = format!(
        "{}{}",
        String::from_utf8_lossy(&plain.stdout),
        String::from_utf8_lossy(&plain.stderr)
    );
    assert!(!plain.status.success(), "{plain_text}");
    let progress = dir.join(".rust-anything/progress.jsonl");
    let progress_before = std::fs::read_to_string(&progress).unwrap_or_default();
    assert!(!progress_before.is_empty());
    let summary = root.join("summary.md");

    let said = ok(cli(&[
        "gate".as_ref(),
        dir.as_os_str(),
        "--sandbox".as_ref(),
        "--held-out-cases".as_ref(),
        "0".as_ref(),
        "--summary-file".as_ref(),
        summary.as_os_str(),
    ]));
    drop(listener);
    assert!(
        said.contains("comparison loosened: port run inside the limits of `record --sandbox`"),
        "{said}"
    );
    assert!(said.contains("Gate passed."), "{said}");
    let receipt = saved(&dir, ".rust-anything/last-gate.json");
    assert_eq!(receipt["passed"], true);
    assert_eq!(receipt["comparison"]["sandboxed"], true);
    assert!(receipt["replay_id"].is_string());
    let page = std::fs::read_to_string(summary).unwrap();
    assert!(page.contains("sandboxed comparison"), "{page}");
    let added = std::fs::read_to_string(&progress).unwrap();
    let added = added.strip_prefix(&progress_before).unwrap();
    assert!(added.contains(r#""sandboxed":true"#), "{added}");
    let _ = std::fs::remove_dir_all(root);
}

fn saved(crate_dir: &Path, name: &str) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(crate_dir.join(name)).unwrap()).unwrap()
}

fn record_sandboxed(root: &Path, crate_dir: &Path, inputs: &str) {
    let file = root.join("inputs.jsonl");
    std::fs::write(&file, inputs).unwrap();
    ok(cli(&[
        "record".as_ref(),
        crate_dir.as_os_str(),
        "--count".as_ref(),
        "0".as_ref(),
        "--inputs".as_ref(),
        file.as_os_str(),
        "--sandbox".as_ref(),
    ]));
    assert_eq!(saved(crate_dir, "recorded-from.json")["sandbox"], true);
}

fn collect_rs(port: u16, unavailable: &str) -> String {
    format!(
        "pub fn collect(host: String) -> Result<String, String> {{\n    \
         match std::net::TcpStream::connect((\"127.0.0.1\", {port})) {{\n        \
         Ok(_) => Ok(host + \": connected\"),\n        \
         Err(_) => {unavailable},\n    }}\n}}\n"
    )
}

const REPLAY_HINT: &str = "recorded with `--sandbox`, replay it with `--sandbox` too";

#[test]
fn a_sandboxed_recording_has_its_gate_in_the_sandbox_and_every_reader_says_so() {
    if !common::have("python3") || !sandbox_runs() {
        return;
    }
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || listener.incoming().for_each(drop));
    let source = format!(
        "import socket\n\n\ndef collect(host: str) -> str:\n    try:\n        \
         socket.create_connection((\"127.0.0.1\", {port}), timeout=5).close()\n    \
         except OSError:\n        return host + \": unavailable\"\n    \
         return host + \": connected\"\n"
    );
    let root = project(
        "unit-gate",
        &[
            (
                "pyproject.toml",
                "[project]\nname = \"probe\"\nversion = \"0.1.0\"\n",
            ),
            ("probe.py", &source),
        ],
    );
    let dir = root.join("rust/probe");
    let run = |args: &[&str]| {
        let out = common::cli()
            .current_dir(&root)
            .args(args)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
        (out.status.success(), text.into_owned())
    };
    let passes = |args: &[&str]| {
        let (passed, said) = run(args);
        assert!(passed, "{said}");
        said
    };
    let fails = |args: &[&str]| {
        let (passed, said) = run(args);
        assert!(!passed, "{said}");
        said
    };
    let tool = |name: &str, arguments: serde_json::Value| {
        let call = serde_json::json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": name, "arguments": arguments },
        });
        rust_anything::mcp::handle(&call).unwrap()["result"].clone()
    };
    passes(&["bridge", ".", "probe.py", "--out", "rust/probe"]);
    record_sandboxed(
        &root,
        &dir,
        "{\"fn\":\"collect\",\"args\":[\"a\"]}\n{\"fn\":\"collect\",\"args\":[\"b\"]}\n",
    );
    assert_eq!(outcome(&dir, "collect"), "a: unavailable");
    let port_rs = dir.join("src/port.rs");
    std::fs::write(&port_rs, collect_rs(port, "Ok(host + \": unavailable\")")).unwrap();
    passes(&["refresh", "rust/probe"]);
    let gate = [
        "gate",
        "rust/probe",
        "--held-out-cases",
        "8",
        "--held-out-seed",
        "7",
    ];
    let sandboxed_gate = [&gate[..], &["--sandbox"]].concat();

    let said = fails(&gate);
    assert!(said.contains("FAIL  behavior"), "{said}");
    assert_eq!(said.matches(REPLAY_HINT).count(), 1, "{said}");
    assert!(!said.contains("the original changed"), "{said}");
    let said = fails(&["diff", "rust/probe"]);
    assert_eq!(said.matches(REPLAY_HINT).count(), 1, "{said}");
    let said = passes(&["diff", "rust/probe", "--sandbox"]);
    assert!(!said.contains(REPLAY_HINT), "{said}");

    let said = passes(&sandboxed_gate);
    let loosened = "comparison loosened: port run inside the limits of `record --sandbox`";
    assert_eq!(said.lines().next(), Some(loosened), "{said}");
    assert!(said.contains("inputs match the original (seed 7"), "{said}");
    assert!(!said.contains(REPLAY_HINT), "{said}");
    let log = std::fs::read_to_string(root.join("rust/audit.jsonl")).unwrap();
    assert!(
        log.lines().last().unwrap().contains(r#""sandboxed":true"#),
        "{log}"
    );
    let said = passes(&["gate", "rust/probe", "--history"]);
    assert!(
        said.contains("  failed\n") && said.contains("  passed in the sandbox\n"),
        "{said}"
    );
    let said = passes(&["map", ".", "--check"]);
    assert!(
        said.contains("| 2/2 in the sandbox | passed in the sandbox |"),
        "{said}"
    );
    let said = passes(&["brief", "rust/probe"]);
    assert!(said.contains("last diff: 2/2 in the sandbox\n"), "{said}");
    let said = passes(&["confidence", "rust/probe"]);
    assert!(
        said.contains(loosened) && said.contains("The saved unit gate passed."),
        "{said}"
    );
    let verdict = dir.join(".rust-anything/last-gate.json");
    let set_aside = root.join("last-gate.json");
    std::fs::rename(&verdict, &set_aside).unwrap();
    let said = passes(&["confidence", "rust/probe"]);
    assert!(said.contains(loosened), "{said}");
    std::fs::rename(&set_aside, &verdict).unwrap();
    let said = passes(&["enable", "rust/probe"]);
    assert_eq!(said.lines().next(), Some(loosened), "{said}");
    assert!(saved(&dir, ".rust-anything/last-diff.json")["replay_id"].is_string());
    let said = passes(&["log", "."]);
    assert!(said.contains("switched on, 2/2 cases match"), "{said}");
    passes(&["disable", "rust/probe"]);
    let said = tool("enable", serde_json::json!({ "crate": dir }));
    assert!(
        said["structuredContent"]["notes"]
            .to_string()
            .contains(loosened),
        "{said}"
    );
    passes(&["disable", "rust/probe"]);
    passes(&["report", "rust/probe", "--min-ms", "1"]);
    let page = std::fs::read_to_string(dir.join("report/REPORT.md")).unwrap();
    assert!(
        page.contains("loosened: port run inside the limits of `record --sandbox`")
            && page.contains("sandboxed comparison")
            && !page.contains("the two do not agree"),
        "{page}"
    );

    let differs = "Ok(host.chars().rev().collect::<String>() + \": unavailable\")";
    std::fs::write(&port_rs, collect_rs(port, differs)).unwrap();
    fails(&sandboxed_gate);
    let receipt = saved(&dir, ".rust-anything/last-gate.json");
    assert_eq!(receipt["failed"], serde_json::json!(["held-out"]));
    let checks = receipt["checks"].as_array().unwrap();
    let held_out = checks.iter().find(|c| c["name"] == "held-out").unwrap();
    let shown = held_out["detail"].as_str().unwrap();
    assert!(
        shown.contains(": unavailable") && !shown.contains(": connected"),
        "the original answered a new input outside the sandbox: {shown}"
    );
    let replay = "rust-anything gate rust/probe --sandbox --held-out-seed 7";
    assert!(
        held_out["fix"].as_str().unwrap().contains(replay),
        "{held_out}"
    );

    passes(&["fuzz", "rust/probe", "--cases", "4", "--keep=all"]);
    assert!(saved(&dir, "recorded-from.json").get("sandbox").is_none());
    let said = tool("gate", serde_json::json!({ "crate": dir, "sandbox": true }));
    assert!(
        said.to_string()
            .contains("needs a recording made with `record --sandbox`"),
        "{said}"
    );
    assert_eq!(saved(&dir, ".rust-anything/last-gate.json"), receipt);
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn new_inputs_of_a_sandboxed_node_replay_stay_inside_on_both_sides() {
    let types = "process.exit(Number(process.versions.node.split('.')[0]) >= 23 ? 0 : 1)";
    if !common::have_with(
        "node",
        &["-e", types],
        "Node with TypeScript support is needed",
    ) || !sandbox_runs()
    {
        return;
    }
    let root = project(
        "node-inputs",
        &[(
            "package.json",
            r#"{ "name": "marks", "private": true, "type": "module" }"#,
        )],
    );
    let marker = root.join("marker.txt");
    let body = format!(
        "  try {{\n    writeFileSync({marker:?}, 'x')\n  }} catch {{\n    \
         return `${{n}}: refused`\n  }}\n  return `${{n}}: wrote`\n}}\n"
    );
    let original = format!(
        "import {{ writeFileSync }} from 'node:fs'\n\n\
         export function touch(n: number): string {{\n{body}"
    );
    std::fs::write(root.join("marks.ts"), original).unwrap();
    let dir = root.join("rust/marks");
    ok(cli(&[
        "bridge".as_ref(),
        root.as_os_str(),
        "marks.ts".as_ref(),
        "--out".as_ref(),
        dir.as_os_str(),
    ]));
    record_sandboxed(&root, &dir, "{\"fn\":\"touch\",\"args\":[1]}\n");
    let port = format!(
        "const {{ writeFileSync }} = require('node:fs')\nexports.touch = (n) => {{\n{body}"
    );
    std::fs::write(dir.join("index.cjs"), port).unwrap();
    common::mark_built(&dir);

    let manifest = rust_anything::bridge::Manifest::load(&dir).unwrap();
    let compared = rust_anything::harness::with_diff_sandbox(&manifest, || {
        rust_anything::fuzz::held_out(&rust_anything::fuzz::HeldOutOptions {
            crate_dir: &dir,
            cases: 5,
            seed: Some(7),
            node_args: &[],
            explore: Default::default(),
        })
    })
    .unwrap();
    assert!(compared.fresh > 0 && compared.failed() == 0, "{compared:?}");
    assert!(!marker.exists(), "an input ran outside the sandbox");
    std::fs::remove_dir_all(&root).unwrap();
}
