mod common;

use rust_anything::bridge::Manifest;
use rust_anything::gate;
use rust_anything::recording;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::{Command, Output};

const PYPROJECT: (&str, &str) = (
    "pyproject.toml",
    "[project]\nname = \"app\"\nversion = \"0.1.0\"\n",
);

const TABLES: &str = "values = [\"hello world one\", \"hello world two\", \"hello world three\"]\n\n\n\
                      def lookup(i):\n    return values[i % len(values)]\n";

fn interpreters() -> Vec<&'static str> {
    let mut found: Vec<(&str, Vec<u8>)> = Vec::new();
    for program in [
        "python3",
        "python3.9",
        "python3.10",
        "python3.11",
        "python3.12",
        "python3.13",
        "python3.14",
        "python3.15",
        "python",
    ] {
        let tracing = Command::new(program)
            .args([
                "-c",
                "import sys; assert sys.version_info >= (3, 9); print(hasattr(sys, 'monitoring'))",
            ])
            .output();
        if let Ok(out) = tracing
            && out.status.success()
            && !found.iter().any(|(_, kind)| *kind == out.stdout)
        {
            found.push((program, out.stdout));
        }
    }
    if found.is_empty() {
        common::python();
    }
    found.into_iter().map(|(program, _)| program).collect()
}

struct Project {
    root: common::Scratch,
    python: PathBuf,
    python_path: Vec<&'static str>,
}

impl Project {
    fn new(python: &str, files: &[(&str, &str)]) -> Self {
        let project = Self {
            root: common::Scratch::unique("ra-python-loaded"),
            python: python.into(),
            python_path: Vec::new(),
        };
        project.write(PYPROJECT.0, PYPROJECT.1);
        for (file, text) in files {
            project.write(file, text);
        }
        project
    }

    fn write(&self, file: &str, text: &str) {
        let path = self.root.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn output(&self, args: &[&str], env: &[(&str, &str)]) -> Output {
        let folders = self.python_path.iter().map(|folder| self.root.join(folder));
        common::cli()
            .args(args)
            .current_dir(&self.root)
            .env("RUST_ANYTHING_PYTHON", &self.python)
            .env("PYTHONPATH", std::env::join_paths(folders).unwrap())
            .envs(env.iter().copied())
            .output()
            .unwrap()
    }

    fn run(&self, args: &[&str]) -> String {
        let out = self.output(args, &[]);
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(out.status.success(), "{:?} {args:?}: {text}", self.python);
        text
    }

    fn recorded(python: &str, unit: &str, files: &[(&str, &str)]) -> Self {
        let project = Self::new(python, files);
        project.bridge(unit);
        project.run(&["record", "rust/port"]);
        project
    }

    fn bridge(&self, unit: &str) {
        self.run(&["bridge", ".", unit, "--out", "rust/port", "--force"]);
    }

    fn port(&self) -> PathBuf {
        self.root.join("rust/port")
    }

    fn saved(&self) -> Value {
        let text = std::fs::read_to_string(self.port().join(recording::RECORDED_FROM)).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    fn manifest(&self) -> Manifest {
        Manifest::load(&self.port()).unwrap()
    }

    fn stale(&self) -> Option<String> {
        recording::stale(&self.port(), &self.manifest())
    }

    fn assert_covered(&self, file: &str) {
        assert_eq!(self.stale(), None, "{:?}", self.python);
        let path = self.root.join(file);
        let before = std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path, format!("{before}\nadded_after_the_recording = 1\n")).unwrap();
        let stale = self.stale();
        std::fs::write(&path, before).unwrap();
        assert!(
            stale
                .as_deref()
                .is_some_and(|why| why.contains(&format!("changed: {file} (imported)"))),
            "{:?} {file}: {stale:?}",
            self.python
        );
    }
}

fn digest_keys(saved: &Value) -> Vec<&str> {
    let digests = saved["file_sha256"].as_object().unwrap();
    digests.keys().map(String::as_str).collect()
}

#[test]
fn a_src_layout_and_a_table_in_a_package_are_covered_and_explain_their_values() {
    for python in interpreters() {
        let project = Project::recorded(
            python,
            "src/app/services/builder.py",
            &[
                (
                    "src/app/__init__.py",
                    "greetings = [\"good morning all\", \"good evening all\", \"good night all\"]\n",
                ),
                ("src/app/services/__init__.py", ""),
                ("src/app/tables.py", TABLES),
                (
                    "src/app/services/builder.py",
                    "from app.tables import lookup\n\nfrom .. import greetings\n\n\n\
                     def build(n: int) -> str:\n    return lookup(n) + \", \" + greetings[n % 3]\n",
                ),
            ],
        );
        let saved = project.saved();
        let loaded = [
            "src/app/__init__.py",
            "src/app/services/__init__.py",
            "src/app/services/builder.py",
            "src/app/tables.py",
        ];
        assert_eq!(saved["loaded"], json!(loaded), "{python}: {saved}");
        assert_eq!(
            saved["ran"],
            json!(["src/app/services/builder.py", "src/app/tables.py"]),
            "{python}: {saved}"
        );
        assert_eq!(digest_keys(&saved), loaded, "{python}");
        project.assert_covered("src/app/tables.py");
        project.assert_covered("src/app/__init__.py");
        project.assert_covered("src/app/services/__init__.py");

        let (port, manifest) = (project.port(), project.manifest());
        project.write(
            "rust/port/src/values.json",
            "[\"hello world one\", \"hello world two\", \"hello world three\"]\n",
        );
        project.write(
            "rust/port/src/port.rs",
            "pub const GREETINGS: [&str; 3] = [\"good morning all\", \"good evening all\", \"good night all\"];\n\
             pub const VALUES: &str = include_str!(\"values.json\");\n",
        );
        let literals = gate::literals_check(&port, &manifest).unwrap();
        assert!(literals.passed, "{python}: {literals:?}");
        let runtime = gate::runtime_check(&port, &manifest);
        assert!(runtime.passed, "{python}: {runtime:?}");
        project.write(
            "rust/port/src/port.rs",
            "pub const ANSWERS: [&str; 3] = [\n    \"hello world one, good morning all\",\n    \
             \"hello world two, good evening all\",\n    \"hello world three, good night all\",\n];\n",
        );
        let literals = gate::literals_check(&port, &manifest).unwrap();
        assert!(!literals.passed, "{python}: {literals:?}");
    }
}

#[test]
fn a_namespace_package_and_modules_loaded_inside_a_function_are_covered() {
    for python in interpreters() {
        let project = Project::recorded(
            python,
            "src/app/unit.py",
            &[
                ("src/app/__init__.py", ""),
                (
                    "src/app/unit.py",
                    "import importlib\n\n\ndef pick(n: int) -> str:\n    \
                     from plugins.words import word\n\n    \
                     kind = importlib.import_module(\".\".join((\"plugins\", \"kinds\")))\n    \
                     return word(n) + kind.kind(n)\n",
                ),
                (
                    "src/plugins/words.py",
                    "def word(n):\n    return \"even\" if n % 2 == 0 else \"odd\"\n",
                ),
                (
                    "src/plugins/kinds.py",
                    "def kind(n):\n    return \" minus\" if n < 0 else \" plus\"\n",
                ),
            ],
        );
        let saved = project.saved();
        assert_eq!(
            saved["ran"],
            json!([
                "src/app/unit.py",
                "src/plugins/kinds.py",
                "src/plugins/words.py"
            ]),
            "{python}: {saved}"
        );
        project.assert_covered("src/plugins/words.py");
        project.assert_covered("src/plugins/kinds.py");
    }
}

#[test]
fn a_module_that_is_only_imported_is_covered_and_not_among_the_files_the_cases_ran() {
    for python in interpreters() {
        let project = Project::recorded(
            python,
            "src/app/unit.py",
            &[
                ("src/app/__init__.py", ""),
                (
                    "src/app/unit.py",
                    "from app import models\nfrom app.steps import double\n\n\n\
                     def total(n: int) -> int:\n    from app import late, lazy\n\n    \
                     return double(n) + models.OFFSET + late.OFFSET + lazy.half(n)\n",
                ),
                (
                    "src/app/models.py",
                    "class Model:\n    size = len(\"abc\")\n\n    def unused(self):\n        \
                     return self.size\n\n\ndef offset():\n    return 3\n\n\nOFFSET = offset()\n",
                ),
                (
                    "src/app/late.py",
                    "def offset():\n    return sum(range(4))\n\n\nOFFSET = offset()\n",
                ),
                (
                    "src/app/lazy.py",
                    "def half(n):\n    return n // 2\n\n\nCHECK = half(4)\n",
                ),
                (
                    "src/app/steps.py",
                    "def step(n):\n    return n + n\n\n\nCHECK = step(1)\n\n\ndef double(n):\n    return step(n)\n",
                ),
            ],
        );
        let saved = project.saved();
        assert_eq!(
            saved["loaded"],
            json!([
                "src/app/__init__.py",
                "src/app/late.py",
                "src/app/lazy.py",
                "src/app/models.py",
                "src/app/steps.py",
                "src/app/unit.py"
            ]),
            "{python}: {saved}"
        );
        assert_eq!(
            saved["ran"],
            json!(["src/app/lazy.py", "src/app/steps.py", "src/app/unit.py"]),
            "{python}: {saved}"
        );
        project.assert_covered("src/app/models.py");
        project.assert_covered("src/app/late.py");
    }
}

#[test]
fn modules_that_are_not_the_repositorys_own_source_are_left_out() {
    let one = "def one():\n    return 1\n";
    for python in interpreters() {
        let mut project = Project::new(
            python,
            &[
                ("src/app/__init__.py", ""),
                ("src/app/own.py", "def double(n):\n    return n + n\n"),
                (
                    "src/app/unit.py",
                    "import bare\nimport debian\nimport editable\nimport installed\n\
                     import packed\nimport ported\n\n\
                     from app import _version\nfrom app.own import double\n\n\n\
                     def total(n: int) -> int:\n    \
                     modules = (bare, debian, editable, installed, packed, ported)\n    \
                     return double(n) + sum(m.one() for m in modules) + _version.size()\n",
                ),
                (
                    "src/app/_version.py",
                    "version = \"1.0\"\n\n\ndef size():\n    return 1\n",
                ),
                (".gitignore", "_version.py\n"),
                (".venv/src/editable.py", one),
                ("vendor/site-packages/bare.py", one),
                ("vendor/dist-packages/debian.py", one),
                ("node_modules/tool/packed.py", one),
                ("rust/ported-rs/rust-anything.json", "{}\n"),
                ("rust/ported-rs/python/ported.py", one),
            ],
        );
        let git = Command::new("git")
            .args(["init", "-q"])
            .current_dir(&project.root)
            .status();
        assert!(git.unwrap().success());
        let venv = project.root.join(".venv");
        let made = Command::new(python)
            .args(["-m", "venv", "--without-pip"])
            .arg(&venv)
            .status();
        assert!(made.unwrap().success(), "{python}: no virtual environment");
        project.python = if cfg!(windows) {
            venv.join("Scripts").join("python.exe")
        } else {
            venv.join("bin").join("python3")
        };
        let packages = Command::new(&project.python)
            .args([
                "-c",
                "import os, sys, sysconfig; print(os.path.relpath(sysconfig.get_path('purelib'), sys.prefix))",
            ])
            .output()
            .unwrap();
        let packages = String::from_utf8(packages.stdout).unwrap();
        std::fs::write(venv.join(packages.trim()).join("installed.py"), one).unwrap();
        project.python_path = vec![
            ".venv/src",
            "vendor/site-packages",
            "vendor/dist-packages",
            "node_modules/tool",
            "rust/ported-rs/python",
        ];
        project.bridge("src/app/unit.py");
        project.run(&["record", "rust/port"]);
        let saved = project.saved();
        assert_eq!(
            saved["loaded"],
            json!(["src/app/__init__.py", "src/app/own.py", "src/app/unit.py"]),
            "{python}: {saved}"
        );
        assert_eq!(
            saved["ran"],
            json!(["src/app/own.py", "src/app/unit.py"]),
            "{python}: {saved}"
        );
        project.write("src/app/_version.py", "version = \"1.1\"\n");
        assert_eq!(project.stale(), None, "{python}");
    }
}

#[test]
fn a_recording_from_given_inputs_that_loses_its_driver_keeps_what_the_cases_before_ran() {
    for python in interpreters() {
        let project = Project::new(
            python,
            &[
                ("src/app/__init__.py", ""),
                (
                    "src/app/unit.py",
                    "import importlib\n\n\ndef pick(name: str) -> int:\n    \
                     while name == \"hang\":\n        pass\n    \
                     return importlib.import_module(\"app.\" + name).answer()\n",
                ),
                ("src/app/first.py", "def answer():\n    return 1\n"),
                ("src/app/second.py", "def answer():\n    return 2\n"),
                (
                    "inputs.jsonl",
                    "{\"fn\": \"pick\", \"args\": [\"first\"]}\n\
                     {\"fn\": \"pick\", \"args\": [\"second\"]}\n\
                     {\"fn\": \"pick\", \"args\": [\"hang\"]}\n",
                ),
            ],
        );
        project.bridge("src/app/unit.py");
        let record = [
            "record",
            "rust/port",
            "--count",
            "0",
            "--inputs",
            "inputs.jsonl",
        ];
        let out = project.output(&record, &[("RUST_ANYTHING_CASE_TIMEOUT", "2")]);
        assert!(out.status.success(), "{python}: {out:?}");
        let saved = project.saved();
        assert_eq!(saved["cases"], json!(2), "{python}: {saved}");
        let ran = json!(["src/app/first.py", "src/app/second.py", "src/app/unit.py"]);
        assert_eq!(saved["ran"], ran, "{python}: {saved}");
        project.assert_covered("src/app/second.py");
    }
}

#[test]
fn recording_again_and_recording_from_tests_note_the_modules_too() {
    for python in interpreters() {
        let project = Project::recorded(
            python,
            "src/app/unit.py",
            &[
                ("src/app/__init__.py", ""),
                ("src/app/tables.py", TABLES),
                (
                    "src/app/unit.py",
                    "from app.tables import lookup\n\n\n\
                     def pick(n: int) -> str:\n    return lookup(n)\n",
                ),
                (
                    "tests/test_unit.py",
                    "import unittest\n\nfrom app.unit import pick\n\n\n\
                     class T(unittest.TestCase):\n    def test_pick(self):\n        \
                     self.assertEqual(pick(4), \"hello world two\")\n",
                ),
            ],
        );
        let first = project.saved();
        assert_eq!(
            first["ran"],
            json!(["src/app/tables.py", "src/app/unit.py"]),
            "{python}: {first}"
        );
        project.write("src/app/tables.py", &TABLES.replace("one", "zero"));
        assert!(project.stale().is_some(), "{python}");
        let again = common::cli()
            .args(["record", "--again"])
            .current_dir(project.port())
            .env("RUST_ANYTHING_PYTHON", python)
            .output()
            .unwrap();
        assert!(again.status.success(), "{python}: {again:?}");
        let second = project.saved();
        assert_eq!(
            (&second["ran"], &second["loaded"]),
            (&first["ran"], &first["loaded"]),
            "{python}: {second}"
        );
        project.assert_covered("src/app/tables.py");

        let mut project = project;
        project.python_path = vec!["src"];
        project.run(&[
            "record",
            "rust/port",
            "--count",
            "2",
            "--from-tests",
            "--",
            python,
            "-m",
            "unittest",
            "discover",
            "-s",
            "tests",
        ]);
        let third = project.saved();
        assert_eq!(
            (&third["ran"], &third["loaded"]),
            (&first["ran"], &first["loaded"]),
            "{python}: {third}"
        );
    }
}

#[test]
fn a_sandboxed_recording_saves_no_list_and_is_read_as_before() {
    if let Err(why) = rust_anything::process::sandbox_ready() {
        eprintln!("skipped: no sandbox here ({why})");
        return;
    }
    for python in interpreters() {
        let project = Project::new(
            python,
            &[
                ("src/app/__init__.py", ""),
                ("src/app/tables.py", TABLES),
                (
                    "src/app/unit.py",
                    "from app.tables import lookup\n\n\n\
                     def pick(n: int) -> str:\n    return lookup(n)\n",
                ),
            ],
        );
        project.bridge("src/app/unit.py");
        project.run(&["record", "rust/port", "--sandbox"]);
        let saved = project.saved();
        assert_eq!(
            (&saved["ran"], &saved["loaded"]),
            (&Value::Null, &Value::Null),
            "{python}: {saved}"
        );
        assert_eq!(digest_keys(&saved), ["src/app/unit.py"], "{python}");
        assert_eq!(project.stale(), None, "{python}");
    }
}

#[test]
fn gate_measures_a_thin_module_by_the_originals_it_runs() {
    if !common::have("python3") {
        return;
    }
    let steps = 2..32;
    let count = steps.len();
    let python_steps: String = steps
        .clone()
        .map(|k| format!("def step_{k}(n):\n    return n * {k} + 1\n\n\n"))
        .collect();
    let python_names: String = steps.clone().map(|k| format!("step_{k}, ")).collect();
    let catalog: String = (0..400)
        .map(|k| format!("class Entry{k}:\n    size = {k}\n\n\n"))
        .collect();
    let project = Project::recorded(
        "python3",
        "app/services/_units.py",
        &[
            ("app/__init__.py", ""),
            ("app/services/__init__.py", ""),
            ("app/services/catalog.py", &catalog),
            (
                "app/services/steps.py",
                &format!("{python_steps}STEPS = [{python_names}]\n"),
            ),
            (
                "app/services/plan.py",
                "from dataclasses import dataclass\n\nfrom app.services import catalog\n\
                 from app.services.steps import STEPS\n\n\n@dataclass\nclass Plan:\n    \
                 label: str\n    totals: list\n\n\ndef build_plan(size):\n    \
                 offset = catalog.Entry7.size\n    \
                 return Plan(\"plan %d\" % (size + offset), [step(size) for step in STEPS])\n",
            ),
            (
                "app/services/_units.py",
                "from dataclasses import asdict\n\nfrom app.services.plan import build_plan\n\n\n\
                 def plan_data(flags: list[bool]) -> dict:\n    \
                 return asdict(build_plan(len(flags)))\n",
            ),
        ],
    );
    let rust_steps: String = steps
        .clone()
        .map(|k| format!("fn step_{k}(n: usize) -> usize {{\n    n * {k} + 1\n}}\n\n"))
        .collect();
    let rust_names: String = steps.map(|k| format!("    step_{k},\n")).collect();
    let rust = format!(
        "#![forbid(unsafe_code)]\n\nuse serde_json::{{Value, json}};\n\n{rust_steps}\
         const STEPS: [fn(usize) -> usize; {count}] = [\n{rust_names}];\n\n\
         pub fn plan_data(flags: Vec<bool>) -> Result<Value, String> {{\n    \
         let size = flags.len();\n    \
         let totals: Vec<usize> = STEPS.iter().map(|step| step(size)).collect();\n    \
         Ok(json!({{ \"label\": format!(\"plan {{}}\", size + 7), \"totals\": totals }}))\n}}\n"
    );
    project.write("rust/port/src/port.rs", &rust);
    project.run(&["refresh", "rust/port"]);
    project.run(&["build", "rust/port"]);
    let out = project.output(&["gate", "--json", "rust/port"], &[]);
    let verdict: Value = serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stderr)));
    let checks = verdict["checks"].as_array().unwrap();
    let size = checks.iter().find(|check| check["name"] == "size").unwrap();
    let counted = "lines of Python in 3 files (the unit and the files the recorded cases ran)";
    assert!(size["detail"].as_str().unwrap().contains(counted), "{size}");
    assert!(out.status.success(), "{verdict:#}");
}
