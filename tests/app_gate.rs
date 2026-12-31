//! `gate` on a port translated by hand and checked with `app replay` (#2804): no
//! rust-anything.json, the recorded cases in rust/app-cases and the port's crate at rust/. Gate
//! runs the Rust checks and replays every recorded case against the port's build.
#![cfg(unix)]

mod common;

use std::path::Path;

use rust_anything::app;
use rust_anything::gate::{self, Check, GateOptions, GateOutcome};

const BUILD: &str = "/bin/sh app.sh";

const LIB: &str = "pub fn greet() -> &'static str {
    \"hello\"
}

#[cfg(test)]
mod tests {
    #[test]
    fn greets() {
        assert_eq!(super::greet(), \"hello\");
    }
}
";

const APP: &str = "case \"$1\" in
  hello) echo hello ;;
  *) echo \"unknown: $1\" >&2; exit 2 ;;
esac
";

/// A repository with a script for the app, one recorded case it passes, and a crate at rust/
/// whose package name is its own (crates that share a name share a build folder).
fn port(tag: &str) -> common::Scratch {
    let repo = common::Scratch::unique(&format!("app-gate-{tag}"));
    let krate = repo.join("rust");
    std::fs::create_dir_all(krate.join("src")).unwrap();
    std::fs::write(
        krate.join("Cargo.toml"),
        format!(
            "[package]\nname = \"app-gate-{tag}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n"
        ),
    )
    .unwrap();
    std::fs::write(krate.join("src/lib.rs"), LIB).unwrap();
    std::fs::write(repo.join("app.sh"), APP).unwrap();
    std::fs::create_dir_all(app::cases_dir(&repo)).unwrap();
    case(&repo, "hello", "hello");
    repo
}

fn case(repo: &Path, name: &str, stdout: &str) {
    std::fs::write(
        app::cases_dir(repo).join(format!("{name}.toml")),
        format!("args = [\"{name}\"]\nstdout = \"{stdout}\\n\"\n"),
    )
    .unwrap();
}

fn gate_on(dir: &Path, build: Option<&str>) -> GateOutcome {
    gate::gate_with(
        dir,
        &[],
        &GateOptions {
            build: build.map(str::to_string),
            ..GateOptions::default()
        },
    )
    .unwrap()
}

fn check<'a>(outcome: &'a GateOutcome, name: &str) -> &'a Check {
    outcome
        .checks
        .iter()
        .find(|c| c.name == name)
        .unwrap_or_else(|| panic!("no `{name}` check: {:#?}", outcome.checks))
}

#[test]
fn a_port_whose_build_passes_every_case_passes_gate() {
    let repo = port("pass");
    let outcome = gate_on(&repo, Some(BUILD));
    assert!(outcome.passed, "{:#?}", outcome.checks);
    let replay = check(&outcome, "app replay");
    assert!(replay.passed);
    assert!(
        replay.detail.contains("1 of 1 recorded cases match"),
        "{}",
        replay.detail
    );
    for name in ["fmt", "clippy", "cargo test", "unsafe", "ported", "tests"] {
        assert!(
            check(&outcome, name).passed,
            "{name}: {:#?}",
            outcome.checks
        );
    }
    assert!(!outcome.checks.iter().any(|c| c.name == "obligations"));
    assert_eq!(outcome.cases, Some((1, 1)));
    assert!(outcome.app_port.is_some());
    assert!(outcome.say.starts_with("Matches"), "{}", outcome.say);
    assert!(
        !repo.join("rust/target").exists(),
        "cargo built inside the port"
    );

    let out = common::cli()
        .args(["gate", "--json", "--build", BUILD])
        .arg(repo.join("rust"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["passed"], true, "{json}");
    assert!(
        json["checks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["name"] == "app replay" && c["passed"] == true),
        "{json}"
    );
}

#[test]
fn a_case_the_build_fails_fails_gate_and_is_named() {
    let repo = port("fail");
    case(&repo, "bye", "bye");
    let outcome = gate_on(&repo, Some(BUILD));
    assert!(!outcome.passed);
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);
    let replay = check(&outcome, "app replay");
    assert!(
        replay.detail.contains("1 of 2 recorded cases differ"),
        "{}",
        replay.detail
    );
    assert!(replay.detail.contains("\nbye: "), "{}", replay.detail);
    assert!(app::passing_build(&repo.join("rust")).is_none());
    assert!(!outcome.say.starts_with("Matches"), "{}", outcome.say);
}

#[test]
fn without_a_build_the_replay_fails_with_the_flag_to_pass() {
    let repo = port("nobuild");
    let outcome = gate_on(&repo.join("rust"), None);
    assert!(!outcome.passed);
    let replay = check(&outcome, "app replay");
    assert!(!replay.passed);
    assert!(replay.detail.contains("no build"), "{}", replay.detail);
    let fix = replay.fix.as_deref().unwrap_or_default();
    assert!(fix.contains("gate") && fix.contains("--build"), "{fix}");
}

#[test]
fn the_build_of_a_full_passing_app_replay_is_saved_for_gate() {
    let repo = port("saved");
    let replay = |extra: &[&str]| {
        common::cli()
            .current_dir(&*repo)
            .args(["app", "replay", ".", "--build", BUILD])
            .args(extra)
            .output()
            .unwrap()
    };
    let selected = replay(&["--case", "hello"]);
    assert!(selected.status.success(), "{selected:?}");
    assert!(app::passing_build(&repo.join("rust")).is_none());

    let full = replay(&[]);
    assert!(full.status.success(), "{full:?}");
    let stdout = String::from_utf8_lossy(&full.stdout);
    assert!(stdout.contains("Saved this build"), "{stdout}");
    let saved = app::passing_build(&repo.join("rust")).unwrap();
    assert_eq!(saved.build, BUILD);
    assert_eq!((saved.passed, saved.total), (1, 1));

    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
    let replay = check(&outcome, "app replay");
    assert!(replay.detail.contains(BUILD), "{}", replay.detail);
    assert!(
        replay.detail.contains("saved from the full replay"),
        "{}",
        replay.detail
    );
}

fn port_with_program(tag: &str, answer: &str) -> common::Scratch {
    let repo = port(tag);
    program(&repo.join("rust/src/main.rs"), answer);
    repo
}

fn program(file: &Path, answer: &str) {
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(
        file,
        format!(
            "fn main() {{
    let loud = std::env::args().any(|a| a == \"--loud\");
    println!(\"{{}}\", if loud {{ \"HELLO\" }} else {{ \"{answer}\" }});
}}
"
        ),
    )
    .unwrap();
}

fn replayed(repo: &Path) -> String {
    app::passing_build(&repo.join("rust")).unwrap().build
}

#[test]
fn without_a_build_gate_builds_the_port_and_replays_its_program() {
    let repo = port_with_program("fresh", "hello");
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
    let replay = check(&outcome, "app replay");
    assert!(
        replay.detail.contains("1 of 1 recorded cases match"),
        "{}",
        replay.detail
    );
    assert!(
        replay.detail.contains("app-gate-fresh"),
        "{}",
        replay.detail
    );
    assert_eq!(outcome.cases, Some((1, 1)));
    assert!(
        !repo.join("rust/target").exists(),
        "cargo built inside the port"
    );
}

#[test]
fn an_edit_after_the_last_pass_is_replayed() {
    let repo = port_with_program("edited", "hello");
    assert!(gate_on(&repo, None).passed);
    program(&repo.join("rust/src/main.rs"), "goodbye");
    let outcome = gate_on(&repo, None);
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);
    let replay = check(&outcome, "app replay");
    assert!(
        replay.detail.contains("1 of 1 recorded cases differ"),
        "{}",
        replay.detail
    );
}

#[test]
fn a_program_older_than_the_code_does_not_pass() {
    let repo = port_with_program("older", "hello");
    assert!(gate_on(&repo, None).passed);
    let build = replayed(&repo);
    assert!(gate_on(&repo, Some(&build)).passed);

    program(&repo.join("rust/src/main.rs"), "goodbye");
    let outcome = gate_on(&repo, Some(&build));
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);
    let replay = check(&outcome, "app replay");
    assert!(
        replay.detail.contains("is older than") && replay.detail.contains("main.rs"),
        "{}",
        replay.detail
    );
    let fix = replay.fix.as_deref().unwrap_or_default();
    assert!(fix.contains("without --build"), "{fix}");

    let out = common::cli()
        .args(["app", "replay", "--json", "--build", &build])
        .arg(&*repo)
        .output()
        .unwrap();
    assert!(!out.status.success(), "{out:?}");
    let said = [out.stdout, out.stderr].concat();
    let said = String::from_utf8_lossy(&said);
    assert!(
        said.contains("main.rs") && said.contains("stale_build"),
        "{said}"
    );
}

#[test]
fn the_arguments_of_the_last_pass_are_kept() {
    let repo = port_with_program("arguments", "hello");
    case(&repo, "hello", "HELLO");
    assert_eq!(gate_on(&repo, None).failed, ["app replay"]);
    let target = repo.join("elsewhere");
    let out = std::process::Command::new("cargo")
        .args(["build", "--quiet", "--manifest-path"])
        .arg(repo.join("rust/Cargo.toml"))
        .env("CARGO_TARGET_DIR", &target)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let build = format!(
        "{} --loud",
        target.join("debug/app-gate-arguments").display()
    );
    assert!(gate_on(&repo, Some(&build)).passed);
    std::fs::remove_dir_all(&target).unwrap();
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
    assert!(replayed(&repo).ends_with(" --loud"), "{}", replayed(&repo));
}

#[test]
fn a_program_renamed_after_the_last_pass_is_built_under_its_new_name() {
    let repo = port_with_program("renamed", "hello");
    assert!(gate_on(&repo, None).passed);
    let manifest = repo.join("rust/Cargo.toml");
    let text = std::fs::read_to_string(&manifest).unwrap();
    std::fs::write(
        &manifest,
        format!("{text}\n[[bin]]\nname = \"new-name\"\npath = \"src/main.rs\"\n"),
    )
    .unwrap();
    program(&repo.join("rust/src/main.rs"), "goodbye");
    let outcome = gate_on(&repo, None);
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);
    let replay = check(&outcome, "app replay");
    assert!(
        replay.detail.contains("1 of 1 recorded cases differ")
            && replay.detail.contains("new-name"),
        "{}",
        replay.detail
    );
    let fix = replay.fix.as_deref().unwrap_or_default();
    assert!(
        fix.contains("fix the port") && !fix.contains("--build"),
        "{fix}"
    );

    program(&repo.join("rust/src/main.rs"), "hello");
    assert!(gate_on(&repo, None).passed);
}

#[test]
fn of_several_programs_gate_asks_which_or_runs_the_default() {
    let repo = port_with_program("several", "hello");
    program(&repo.join("rust/src/bin/helper.rs"), "help");
    let outcome = gate_on(&repo, None);
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);
    let replay = check(&outcome, "app replay");
    assert!(
        replay.detail.contains("app-gate-several") && replay.detail.contains("helper"),
        "{}",
        replay.detail
    );
    let fix = replay.fix.as_deref().unwrap_or_default();
    assert!(fix.contains("--build"), "{fix}");

    let manifest = repo.join("rust/Cargo.toml");
    let text = std::fs::read_to_string(&manifest).unwrap();
    std::fs::write(
        &manifest,
        text.replace(
            "edition = \"2021\"\n",
            "edition = \"2021\"\ndefault-run = \"app-gate-several\"\n",
        ),
    )
    .unwrap();
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
}

fn git(repo: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(repo)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

fn committed_port(tag: &str) -> common::Scratch {
    let repo = port_with_program(tag, "hello");
    let out = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline", "--manifest-path"])
        .arg(repo.join("rust/Cargo.toml"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    git(&repo, &["init", "--quiet"]);
    git(&repo, &["add", "--all"]);
    git(&repo, &["commit", "--quiet", "-m", "port"]);
    repo
}

#[test]
fn a_second_copy_of_the_port_stays_clean_too() {
    let first = committed_port("copies");
    assert!(gate_on(&first, None).passed);
    let second = common::Scratch::unique("app-gate-copies-second");
    git(&second, &["clone", "--quiet", first.to_str().unwrap(), "."]);
    for _ in 0..2 {
        assert!(gate_on(&second, None).passed);
        assert!(second.join("rust/target/CACHEDIR.TAG").is_file());
        assert_eq!(git(&second, &["status", "--porcelain"]), "");
    }
}

#[test]
fn a_passing_gate_changes_nothing_git_sees() {
    let repo = committed_port("clean");
    assert!(gate_on(&repo, None).passed);
    assert_eq!(git(&repo, &["status", "--porcelain"]), "");

    let replay = app::replay(&app::ReplayOptions {
        repo: &repo,
        build: Some(BUILD),
        timeout_secs: None,
        port: None,
        case: None,
    })
    .unwrap();
    git(&repo, &["add", "--all"]);
    git(&repo, &["commit", "--quiet", "-m", "report"]);
    assert!(gate_on(&repo, None).passed);
    assert_eq!(git(&repo, &["status", "--porcelain"]), "");

    program(&repo.join("rust/src/main.rs"), "goodbye");
    assert!(!gate_on(&repo, None).passed);
    let report = std::fs::read_to_string(&replay.report).unwrap();
    assert!(report.contains("Passed: 0/1"), "{report}");
    program(&repo.join("rust/src/main.rs"), "hello");
    assert!(gate_on(&repo, None).passed);
    let report = std::fs::read_to_string(&replay.report).unwrap();
    assert!(report.contains("Passed: 1/1"), "{report}");
}

fn manifest(repo: &Path, old: &str, new: &str, extra: &str) {
    let file = repo.join("rust/Cargo.toml");
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains(old), "{text}");
    std::fs::write(&file, text.replacen(old, new, 1) + extra).unwrap();
}

fn recorded_as(repo: &Path, run: &[&str]) {
    let mut config = app::Config::new("app");
    config.run = run.iter().map(|w| w.to_string()).collect();
    std::fs::write(
        app::cases_dir(repo).join(app::CONFIG_FILE),
        serde_json::to_string(&config).unwrap(),
    )
    .unwrap();
}

fn built_by_hand(repo: &Path, folder: &str, name: &str) -> String {
    built_with(repo, "rust", &[], folder, &format!("debug/{name}"))
}

fn built_with(repo: &Path, krate: &str, flags: &[&str], folder: &str, program: &str) -> String {
    let target = repo.join(folder);
    let out = std::process::Command::new("cargo")
        .args(["build", "--quiet"])
        .args(flags)
        .arg("--manifest-path")
        .arg(repo.join(krate).join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", &target)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    target.join(program).display().to_string()
}

fn executable(file: &Path, text: &str) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
    std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn a_source_moved_in_with_an_old_date_is_built() {
    let repo = port_with_program("moved", "hello");
    let main = repo.join("rust/src/main.rs");
    let (right, wrong) = (repo.join("right.rs"), repo.join("wrong.rs"));
    program(&wrong, "goodbye");
    assert!(gate_on(&repo, None).passed);

    std::fs::rename(&main, &right).unwrap();
    std::fs::rename(&wrong, &main).unwrap();
    let outcome = gate_on(&repo, None);
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);

    std::fs::rename(&right, &main).unwrap();
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
}

#[test]
fn a_file_only_the_build_script_reads_counts_with_an_old_date_too() {
    let repo = port("template");
    std::fs::write(
        repo.join("rust/build.rs"),
        "fn main() {
    println!(\"cargo:rerun-if-changed=answers\");
    let answer = std::fs::read_to_string(\"answers/hello.txt\").unwrap();
    println!(\"cargo:rustc-env=ANSWER={answer}\");
}
",
    )
    .unwrap();
    std::fs::write(
        repo.join("rust/src/main.rs"),
        "fn main() {\n    println!(\"{}\", env!(\"ANSWER\"));\n}\n",
    )
    .unwrap();
    std::fs::create_dir_all(repo.join("rust/answers")).unwrap();
    std::fs::write(repo.join("rust/answers/hello.txt"), "hello").unwrap();
    assert!(gate_on(&repo, None).passed);
    let answer = repo.join("rust/answers/hello.txt");
    let date = std::fs::metadata(&answer).unwrap().modified().unwrap();
    std::fs::write(&answer, "goodbye").unwrap();
    let file = std::fs::File::options().write(true).open(&answer).unwrap();
    file.set_modified(date).unwrap();
    let outcome = gate_on(&repo, None);
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);

    std::fs::write(&answer, "hello").unwrap();
    let build = built_by_hand(&repo, "elsewhere", "app-gate-template");
    assert!(gate_on(&repo, Some(&build)).passed);
    std::fs::write(&answer, "goodbye").unwrap();
    let outcome = gate_on(&repo, Some(&build));
    assert!(
        check(&outcome, "app replay")
            .detail
            .contains("is older than"),
        "{:#?}",
        outcome.checks
    );
}

#[test]
fn a_file_the_build_script_reads_in_silence_counts() {
    let repo = port("silent");
    std::fs::write(
        repo.join("rust/build.rs"),
        "fn main() {
    println!(\"cargo:rerun-if-env-changed=APP_GATE_SILENT\");
    let answer = std::fs::read_to_string(\"src/answer.c\").unwrap();
    println!(\"cargo:rustc-env=ANSWER={answer}\");
}
",
    )
    .unwrap();
    std::fs::write(
        repo.join("rust/src/main.rs"),
        "fn main() {\n    println!(\"{}\", env!(\"ANSWER\"));\n}\n",
    )
    .unwrap();
    std::fs::write(repo.join("rust/src/answer.c"), "hello").unwrap();
    assert!(gate_on(&repo, None).passed);
    std::fs::write(repo.join("rust/src/answer.c"), "goodbye").unwrap();
    let outcome = gate_on(&repo, None);
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);
}

#[test]
fn a_test_moved_in_with_an_old_date_runs() {
    let repo = port_with_program("tests", "hello");
    std::fs::create_dir_all(repo.join("rust/tests")).unwrap();
    let test = |right: bool| {
        format!(
            "#[test]\nfn greets() {{\n    assert_eq!(1, {});\n}}\n",
            2 - u8::from(right)
        )
    };
    std::fs::write(repo.join("rust/tests/greets.rs"), test(true)).unwrap();
    std::fs::write(repo.join("wrong.rs"), test(false)).unwrap();
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
    std::fs::rename(repo.join("wrong.rs"), repo.join("rust/tests/greets.rs")).unwrap();
    let outcome = gate_on(&repo, None);
    assert_eq!(outcome.failed, ["cargo test"], "{:#?}", outcome.checks);
}

#[test]
fn the_original_does_not_count_as_the_port() {
    let repo = port_with_program("original", "goodbye");
    recorded_as(&repo, &["/bin/sh", "app.sh"]);
    let opts = app::ReplayOptions {
        repo: &repo,
        build: Some(BUILD),
        timeout_secs: None,
        port: None,
        case: None,
    };
    let tested = app::tested(&opts);
    let outcome = app::replay(&opts).unwrap();
    assert!(outcome.failures.is_empty());
    assert_eq!(
        app::save_passing_build(&opts, &outcome, tested, false),
        None
    );

    let outcome = gate_on(&repo, None);
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);
    let outcome = gate_on(&repo, Some("sh ./app.sh"));
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);
    let replay = check(&outcome, "app replay");
    assert!(
        replay.detail.contains("the original's own command")
            && replay.detail.contains("`env sh ./app.sh`"),
        "{}",
        replay.detail
    );
    assert!(gate_on(&repo, Some("env sh ./app.sh")).passed);

    executable(&repo.join("app.sh"), &format!("#!/bin/sh\n{APP}"));
    let outcome = gate_on(&repo, Some("./app.sh"));
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);
    let outcome = gate_on(&repo, Some("/usr/bin/env PORT=rust ./app.sh"));
    assert!(outcome.passed, "{:#?}", outcome.checks);
}

#[test]
fn a_saved_script_counts_for_the_code_it_passed_with() {
    let repo = port_with_program("script", "hello");
    executable(&repo.join("run.sh"), "#!/bin/sh\necho hello\n");
    assert!(gate_on(&repo, Some("./run.sh")).passed);
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
    assert!(
        check(&outcome, "app replay")
            .detail
            .contains("saved from the full replay"),
        "{:#?}",
        outcome.checks
    );

    let refused = |outcome: GateOutcome| {
        assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);
        let replay = check(&outcome, "app replay");
        assert!(replay.detail.contains("./run.sh"), "{}", replay.detail);
        let fix = replay.fix.as_deref().unwrap_or_default();
        assert!(fix.contains("--build") && fix.contains("./run.sh"), "{fix}");
    };
    program(&repo.join("rust/src/main.rs"), "goodbye");
    refused(gate_on(&repo, None));
    let outcome = gate_on(&repo, Some("./run.sh"));
    assert!(outcome.passed, "{:#?}", outcome.checks);
    let replay = check(&outcome, "app replay");
    assert!(
        replay.detail.contains("gate cannot see whether"),
        "{}",
        replay.detail
    );
    assert!(gate_on(&repo, None).passed);
    std::fs::write(repo.join("rust/src/page.html"), "new").unwrap();
    refused(gate_on(&repo, None));
    assert!(gate_on(&repo, Some("./run.sh")).passed);
    executable(&repo.join("run.sh"), "#!/bin/sh\necho hello # again\n");
    refused(gate_on(&repo, None));

    assert!(gate_on(&repo, Some("./run.sh")).passed);
    let saved = repo.join("rust").join(app::PASSING_BUILD);
    let mut old: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&saved).unwrap()).unwrap();
    old.as_object_mut().unwrap().remove("tested").unwrap();
    std::fs::write(&saved, old.to_string()).unwrap();
    let outcome = gate_on(&repo, None);
    let replay = check(&outcome, "app replay");
    assert!(
        replay.detail.contains("did not note") && !replay.detail.contains("changed since"),
        "{}",
        replay.detail
    );
    refused(outcome);
}

#[test]
fn a_file_the_program_writes_to_is_no_part_of_its_build() {
    let repo = port_with_program("data", "hello");
    std::fs::write(
        repo.join("rust/src/main.rs"),
        "fn main() {
    let count = std::env::args().nth(1).unwrap();
    let text = std::fs::read_to_string(&count).unwrap();
    std::fs::write(&count, text + \".\").unwrap();
    println!(\"hello\");
}
",
    )
    .unwrap();
    let count = repo.join("count.txt");
    std::fs::write(&count, "").unwrap();
    let built = built_by_hand(&repo, "elsewhere", "app-gate-data");
    let build = format!("{built} {}", count.display());
    let outcome = gate_on(&repo, Some(&build));
    assert!(outcome.passed, "{:#?}", outcome.checks);
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
    assert_eq!(std::fs::read_to_string(&count).unwrap(), "..");
}

#[test]
fn a_script_named_like_the_program_runs_as_it_was_given() {
    let repo = port_with_program("wrapped", "hello");
    case(&repo, "hello", "HELLO");
    let program = built_by_hand(&repo, "elsewhere", "app-gate-wrapped");
    executable(
        &repo.join("bin/app-gate-wrapped"),
        &format!("#!/bin/sh\nexec {program} --loud\n"),
    );
    assert!(gate_on(&repo, Some("bin/app-gate-wrapped")).passed);
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
}

#[test]
fn a_word_that_only_ends_like_the_program_stays_as_it_was_given() {
    let repo = port_with_program("words", "goodbye");
    executable(
        &repo.join("docker"),
        "#!/bin/sh\n[ \"$3\" = myorg/app-gate-words ] && echo hello\n",
    );
    assert!(gate_on(&repo, Some("./docker run --rm myorg/app-gate-words")).passed);
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);

    std::fs::write(
        repo.join("rust/src/main.rs"),
        "fn main() {
    println!(\"{}\", std::env::var(\"MODE\").unwrap_or_default());
}
",
    )
    .unwrap();
    let program = built_by_hand(&repo, "elsewhere", "app-gate-words");
    let build = format!("/bin/sh -c 'MODE=hello exec {program}'");
    let outcome = gate_on(&repo, Some(&build));
    assert!(outcome.passed, "{:#?}", outcome.checks);
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
}

#[test]
fn a_program_gate_does_not_build_runs_as_it_was_given() {
    let edited = |repo: &Path, file: &str| {
        program(&repo.join(file), "goodbye");
        let outcome = gate_on(repo, None);
        assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);
        let replay = check(&outcome, "app replay");
        assert!(replay.detail.contains("changed since"), "{}", replay.detail);
    };
    let repo = port("example");
    program(&repo.join("rust/examples/app-gate-shown.rs"), "hello");
    let flags = ["--example", "app-gate-shown"];
    let program_at = "debug/examples/app-gate-shown";
    let build = built_with(&repo, "rust", &flags, "elsewhere", program_at);
    assert!(gate_on(&repo, Some(&build)).passed);
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
    edited(&repo, "rust/examples/app-gate-shown.rs");

    let repo = port("excluded");
    std::fs::create_dir_all(repo.join("cli/src")).unwrap();
    std::fs::write(
        repo.join("cli/Cargo.toml"),
        "[package]\nname = \"app-gate-excluded-cli\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
         [dependencies]\napp-gate-excluded = { path = \"../rust\" }\n\n[workspace]\n",
    )
    .unwrap();
    std::fs::write(
        repo.join("cli/src/main.rs"),
        "fn main() {\n    println!(\"{}\", app_gate_excluded::greet());\n}\n",
    )
    .unwrap();
    let build = built_with(
        &repo,
        "cli",
        &[],
        "elsewhere",
        "debug/app-gate-excluded-cli",
    );
    assert!(gate_on(&repo, Some(&build)).passed);
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
    edited(&repo, "cli/src/main.rs");
}

#[test]
fn a_build_with_another_profile_runs_as_it_was_given() {
    let repo = port_with_program("profile", "hello");
    std::fs::write(
        repo.join("rust/src/main.rs"),
        "fn main() {
    println!(\"{}\", if cfg!(debug_assertions) { \"hello\" } else { \"\" });
}
",
    )
    .unwrap();
    manifest(
        &repo,
        "\n\n",
        "\n\n",
        "\n[profile.dist]\ninherits = \"release\"\ndebug-assertions = true\n",
    );
    let flags = ["--profile", "dist"];
    let build = built_with(&repo, "rust", &flags, "elsewhere", "dist/app-gate-profile");
    assert!(gate_on(&repo, Some(&build)).passed);
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
}

#[test]
fn a_program_behind_another_command_is_built_again() {
    let repo = port_with_program("behind", "hello");
    let built = built_by_hand(&repo, "elsewhere", "app-gate-behind");
    let build = format!("/usr/bin/env A=1 {built} quiet");
    assert!(gate_on(&repo, Some(&build)).passed);
    program(&repo.join("rust/src/main.rs"), "goodbye");
    let outcome = gate_on(&repo, Some(&build));
    assert!(
        check(&outcome, "app replay")
            .detail
            .contains("is older than"),
        "{:#?}",
        outcome.checks
    );
    let outcome = gate_on(&repo, None);
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);
    program(&repo.join("rust/src/main.rs"), "hello");
    assert!(gate_on(&repo, None).passed);
    let build = replayed(&repo);
    assert!(
        build.starts_with("/usr/bin/env A=1 ") && build.ends_with(" quiet"),
        "{build}"
    );
}

#[test]
fn a_saved_cargo_run_runs_the_code_as_it_is() {
    let repo = port_with_program("run", "hello");
    program(&repo.join("wrong.rs"), "goodbye");
    let build = "cargo run --quiet --release --manifest-path rust/Cargo.toml --";
    assert!(gate_on(&repo, Some(build)).passed);
    assert!(gate_on(&repo, None).passed);
    std::fs::rename(repo.join("wrong.rs"), repo.join("rust/src/main.rs")).unwrap();
    let outcome = gate_on(&repo, None);
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);
}

#[test]
fn compiling_does_not_count_against_the_first_case() {
    let repo = port_with_program("slow", "hello");
    std::fs::write(
        repo.join("rust/build.rs"),
        "fn main() {
    std::thread::sleep(std::time::Duration::from_secs(8));
}
",
    )
    .unwrap();
    let mut config = app::Config::new("app");
    config.run = vec!["node".into(), "cli.js".into()];
    config.timeout_secs = 6;
    std::fs::write(
        app::cases_dir(&repo).join(app::CONFIG_FILE),
        serde_json::to_string(&config).unwrap(),
    )
    .unwrap();
    let build = "cargo run --quiet --release --manifest-path rust/Cargo.toml --";
    let outcome = gate_on(&repo, Some(build));
    assert!(outcome.passed, "{:#?}", outcome.checks);
}

#[test]
fn a_program_finds_what_cargo_puts_beside_it() {
    let repo = port("beside");
    program(&repo.join("rust/src/bin/helper.rs"), "hello");
    std::fs::write(
        repo.join("rust/src/main.rs"),
        "fn main() {
    let me = std::env::current_exe().unwrap();
    let out = std::process::Command::new(me.with_file_name(\"helper\"))
        .output()
        .unwrap();
    print!(\"{}\", String::from_utf8(out.stdout).unwrap());
}
",
    )
    .unwrap();
    manifest(
        &repo,
        "edition = \"2021\"\n",
        "edition = \"2021\"\ndefault-run = \"app-gate-beside\"\n",
        "",
    );
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
}

#[test]
fn a_build_folder_the_port_sets_is_cleared_too() {
    let repo = port_with_program("folders", "hello");
    std::fs::create_dir_all(repo.join("rust/.cargo")).unwrap();
    std::fs::write(
        repo.join("rust/.cargo/config.toml"),
        "[build]\nbuild-dir = \"../steps\"\n",
    )
    .unwrap();
    program(&repo.join("wrong.rs"), "goodbye");
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
    std::fs::rename(repo.join("wrong.rs"), repo.join("rust/src/main.rs")).unwrap();
    let outcome = gate_on(&repo, None);
    let replay = check(&outcome, "app replay");
    assert!(
        replay.detail.contains("1 of 1 recorded cases differ"),
        "{}",
        replay.detail
    );
}

#[test]
fn a_program_that_needs_a_feature_is_built_with_it() {
    let repo = port_with_program("feature", "hello");
    manifest(
        &repo,
        "\n\n",
        "\n\n",
        "\n[features]\ndefault = [\"cli\"]\ncli = []\n\n[[bin]]\nname = \"app-gate-feature\"\n\
         path = \"src/main.rs\"\nrequired-features = [\"cli\"]\n",
    );
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);

    manifest(&repo, "default = [\"cli\"]", "default = []", "");
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);

    program(&repo.join("rust/src/bin/helper.rs"), "help");
    std::fs::remove_dir_all(repo.join("rust/.rust-anything")).unwrap();
    manifest(
        &repo,
        "edition = \"2021\"\n",
        "edition = \"2021\"\ndefault-run = \"app-gate-feature\"\n",
        "",
    );
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
}

#[test]
fn features_a_plain_build_leaves_out_are_named() {
    let repo = port_with_program("optional", "hello");
    std::fs::write(
        repo.join("rust/src/main.rs"),
        "fn main() {
    println!(\"{}\", if cfg!(feature = \"full\") { \"hello\" } else { \"\" });
}
",
    )
    .unwrap();
    manifest(&repo, "\n\n", "\n\n", "\n[features]\nfull = []\n");
    let outcome = gate_on(&repo, None);
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);
    let replay = check(&outcome, "app replay");
    assert!(
        replay.detail.contains("without the features full"),
        "{}",
        replay.detail
    );

    let flags = ["--features", "full"];
    let build = built_with(
        &repo,
        "rust",
        &flags,
        "elsewhere",
        "debug/app-gate-optional",
    );
    let passed = "debug/app-gate-optional` passed on";
    assert!(gate_on(&repo, Some(&build)).passed);
    let outcome = gate_on(&repo, None);
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);
    let replay = check(&outcome, "app replay");
    assert!(replay.detail.contains(passed), "{}", replay.detail);

    program(&repo.join("rust/src/main.rs"), "goodbye");
    for _ in 0..2 {
        let outcome = gate_on(&repo, None);
        let replay = check(&outcome, "app replay");
        assert!(
            !replay.passed && replay.detail.contains(passed),
            "{}",
            replay.detail
        );
    }
    program(&repo.join("rust/src/main.rs"), "hello");
    let outcome = gate_on(&repo, None);
    let replay = check(&outcome, "app replay");
    assert!(
        replay.passed && replay.detail.contains("without the features full"),
        "{}",
        replay.detail
    );

    program(&repo.join("rust/src/main.rs"), "goodbye");
    let outcome = gate_on(&repo, None);
    let replay = check(&outcome, "app replay");
    assert!(
        !replay.passed && !replay.detail.contains("passed on"),
        "{}",
        replay.detail
    );
}

#[test]
fn a_program_in_a_crate_of_the_workspace_is_found() {
    let repo = port("member");
    manifest(
        &repo,
        "[workspace]\n",
        "[workspace]\nmembers = [\"cli\"]\n",
        "",
    );
    let cli = repo.join("rust/cli");
    std::fs::create_dir_all(cli.join("src")).unwrap();
    std::fs::write(
        cli.join("Cargo.toml"),
        "[package]\nname = \"app-gate-member-cli\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    program(&cli.join("src/main.rs"), "hello");
    program(&repo.join("wrong.rs"), "goodbye");
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
    std::fs::rename(repo.join("wrong.rs"), cli.join("src/main.rs")).unwrap();
    let outcome = gate_on(&repo, None);
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);

    program(&repo.join("rust/src/main.rs"), "help");
    program(&cli.join("src/main.rs"), "hello");
    let out = std::process::Command::new("cargo")
        .args(["build", "--quiet", "--workspace", "--manifest-path"])
        .arg(repo.join("rust/Cargo.toml"))
        .env("CARGO_TARGET_DIR", repo.join("elsewhere"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let build = "elsewhere/debug/app-gate-member-cli";
    assert!(gate_on(&repo, Some(build)).passed);
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
}

#[test]
fn cargo_settings_inside_the_port_count_from_every_folder() {
    let repo = port("settings");
    std::fs::create_dir_all(repo.join("rust/.cargo")).unwrap();
    std::fs::write(
        repo.join("rust/.cargo/config.toml"),
        "[env]\nAPP_GATE_GREETING = \"hello\"\n",
    )
    .unwrap();
    std::fs::write(
        repo.join("rust/src/main.rs"),
        "fn main() {\n    println!(\"{}\", env!(\"APP_GATE_GREETING\"));\n}\n",
    )
    .unwrap();
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
}

fn port_with_build_script(tag: &str, made: &str) -> common::Scratch {
    let repo = port(tag);
    std::fs::write(
        repo.join("rust/build.rs"),
        format!("fn main() {{\n    std::fs::write(\"src/made.rs\", {made}).unwrap();\n}}\n"),
    )
    .unwrap();
    std::fs::write(
        repo.join("rust/src/main.rs"),
        "mod made;\n\nfn main() {\n    println!(\"{}\", made::ANSWER);\n    \
         assert!(!made::AT.is_empty());\n}\n",
    )
    .unwrap();
    let out = std::process::Command::new("rustfmt")
        .arg(repo.join("rust/build.rs"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    repo
}

#[test]
fn a_build_script_may_write_the_sources() {
    let repo = port_with_build_script(
        "writes",
        "\"pub const ANSWER: &str = \\\"hello\\\";\\npub const AT: &str = \\\"now\\\";\\n\"",
    );
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
    let build = replayed(&repo);
    for _ in 0..2 {
        let outcome = gate_on(&repo, Some(&build));
        assert!(outcome.passed, "{:#?}", outcome.checks);
    }
    assert!(gate_on(&repo, None).passed);
}

#[test]
fn a_build_script_may_write_something_new_each_time() {
    let repo = port_with_build_script(
        "stamps",
        "format!(\n        \"pub const ANSWER: &str = \\\"hello\\\";\\npub const AT: &str = \\\"{:?}\\\";\\n\",\n        \
         std::time::UNIX_EPOCH.elapsed().unwrap()\n    )",
    );
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);
}

#[test]
fn a_program_replaced_while_the_cases_run_is_named() {
    let repo = port("swapped");
    let shared = rust_anything::cache::shared_dir().join("release/app-gate-swapped");
    std::fs::write(repo.join("rust/place.txt"), shared.to_str().unwrap()).unwrap();
    std::fs::write(
        repo.join("rust/src/main.rs"),
        "fn main() {
    if std::env::args().any(|a| a == \"a-swap\") {
        let place = include_str!(\"../place.txt\");
        std::fs::remove_file(place).unwrap();
        std::fs::copy(\"/usr/bin/true\", place).unwrap();
    }
    println!(\"hello\");
}
",
    )
    .unwrap();
    case(&repo, "a-swap", "hello");
    std::fs::remove_file(app::cases_dir(&repo).join("hello.toml")).unwrap();
    let outcome = gate_on(&repo, None);
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);
    let replay = check(&outcome, "app replay");
    assert!(
        replay.detail.contains("while the recorded cases ran"),
        "{}",
        replay.detail
    );
}

#[test]
fn two_gates_at_once_do_not_disturb_each_other() {
    let repo = port_with_program("twice", "hello");
    std::fs::write(
        repo.join("rust/build.rs"),
        "fn main() {\n    std::thread::sleep(std::time::Duration::from_secs(1));\n}\n",
    )
    .unwrap();
    let gate = || {
        let mut gate = common::cli();
        gate.arg("gate").arg(&*repo);
        gate.stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        gate.spawn().unwrap()
    };
    for delay in [500, 900] {
        let main = repo.join("rust/src/main.rs");
        let text = std::fs::read_to_string(&main).unwrap();
        std::fs::write(&main, format!("{text}\nconst _: u32 = {delay};\n")).unwrap();
        let first = gate();
        std::thread::sleep(std::time::Duration::from_millis(delay));
        for gate in [gate(), first] {
            let out = gate.wait_with_output().unwrap();
            assert!(out.status.success(), "after {delay} ms: {out:?}");
        }
    }
}

#[test]
fn a_second_gate_leaves_the_program_of_the_first_alone() {
    let repo = port("waits");
    let started = repo.join("started");
    let answering = |answer: &str| {
        std::fs::write(
            repo.join("rust/src/main.rs"),
            format!(
                "fn main() {{
    std::fs::write(include_str!(\"../place.txt\"), \"\").unwrap();
    std::thread::sleep(std::time::Duration::from_millis(400));
    println!(\"{answer}\");
}}
"
            ),
        )
        .unwrap();
    };
    std::fs::write(repo.join("rust/place.txt"), started.to_str().unwrap()).unwrap();
    for n in 0..40 {
        case(&repo, &format!("b{n}"), "hello");
    }
    answering("hello");
    let gate = || {
        let mut gate = common::cli();
        gate.arg("gate").arg(&*repo);
        gate.stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());
        gate.spawn().unwrap()
    };
    let first = gate();
    for _ in 0..600 {
        if started.exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    answering("goodbye");
    let second = gate();
    let first = first.wait_with_output().unwrap();
    let said = String::from_utf8_lossy(&first.stdout);
    assert!(said.contains("41 of 41 recorded cases match"), "{said}");
    let second = second.wait_with_output().unwrap();
    let said = String::from_utf8_lossy(&second.stdout);
    assert!(said.contains("41 of 41 recorded cases differ"), "{said}");
}

#[test]
fn a_fresh_checkout_gives_the_program_the_recorded_arguments() {
    let repo = port_with_program("given", "hello");
    case(&repo, "hello", "HELLO");
    recorded_as(&repo, &["/bin/sh", "app.sh", "--loud"]);
    let outcome = gate_on(&repo, None);
    assert!(outcome.passed, "{:#?}", outcome.checks);

    std::fs::remove_dir_all(repo.join("rust/.rust-anything")).unwrap();
    recorded_as(&repo, &["/bin/sh", "-e", "app.sh"]);
    let outcome = gate_on(&repo, None);
    let replay = check(&outcome, "app replay");
    assert!(
        !replay.passed && replay.detail.contains("`/bin/sh -e app.sh`"),
        "{}",
        replay.detail
    );
}

#[test]
fn a_checkout_nobody_may_write_gets_a_verdict() {
    let repo = port_with_program("readonly", "hello");
    let out = std::process::Command::new("cargo")
        .args(["generate-lockfile", "--offline", "--manifest-path"])
        .arg(repo.join("rust/Cargo.toml"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let mode = |mode: &str| {
        let out = std::process::Command::new("chmod")
            .args(["-R", mode])
            .arg(&*repo)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
    };
    mode("a-w");
    let outcome = gate::gate_with(&repo, &[], &GateOptions::default());
    mode("u+w");
    let outcome = outcome.unwrap();
    assert!(outcome.passed, "{:#?}", outcome.checks);
}

#[test]
fn a_program_built_from_another_folder_is_refused() {
    let repo = port_with_program("folder", "hello");
    built_by_hand(&repo, "rust/target", "app-gate-folder");
    let copy = common::Scratch::unique("app-gate-folder-copy");
    let out = std::process::Command::new("cp")
        .arg("-Rp")
        .arg(format!("{}/.", repo.display()))
        .arg(&*copy)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    program(&copy.join("rust/src/main.rs"), "goodbye");
    let outcome = gate_on(&copy, Some("rust/target/debug/app-gate-folder"));
    assert_eq!(outcome.failed, ["app replay"], "{:#?}", outcome.checks);
    let replay = check(&outcome, "app replay");
    assert!(
        replay.detail.contains("was built from"),
        "{}",
        replay.detail
    );
}

#[test]
fn obligations_the_repository_keeps_are_checked() {
    let repo = port("obligations");
    std::fs::write(
        repo.join(rust_anything::obligations::standing::DECISIONS_FILE),
        "this = = is not toml\n",
    )
    .unwrap();
    let outcome = gate_on(&repo, Some(BUILD));
    assert!(!outcome.passed);
    assert_eq!(outcome.failed, ["obligations"], "{:#?}", outcome.checks);
    let obligations = check(&outcome, "obligations");
    assert!(
        obligations.detail.contains("could not be checked"),
        "{}",
        obligations.detail
    );
    assert!(
        obligations
            .fix
            .as_deref()
            .is_some_and(|f| f.contains("obligations") && f.contains("--check")),
        "{:?}",
        obligations.fix
    );
}

#[test]
fn a_folder_without_a_crate_keeps_its_refusal() {
    let empty = common::Scratch::unique("app-gate-empty");
    let err = format!("{:#}", gate::gate(&empty, &[]).unwrap_err());
    assert!(
        err.contains("run `rust-anything bridge` first"),
        "the refusal of a folder with neither changed: {err}"
    );

    let recorded = common::Scratch::unique("app-gate-uncrated");
    std::fs::create_dir_all(app::cases_dir(&recorded)).unwrap();
    case(&recorded, "hello", "hello");
    for dir in [recorded.to_path_buf(), recorded.join("rust")] {
        let err = format!("{:#}", gate::gate(&dir, &[]).unwrap_err());
        assert!(!err.contains("bridge"), "{err}");
        assert!(err.contains("app replay"), "{err}");
        assert!(err.contains("Cargo.toml"), "{err}");
    }
}
