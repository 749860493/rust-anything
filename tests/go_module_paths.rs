mod common;

use std::path::Path;

use rust_anything::lang::Lang;
use rust_anything::{bridge, harness};

#[test]
fn record_resolves_versioned_go_modules_in_directories_with_spaces() {
    if !common::have("go") {
        return;
    }

    let temp = std::env::temp_dir().join(format!(
        "rust-anything go module paths {}",
        std::process::id()
    ));
    let result = ["example.com/textkit/v2", "gopkg.in/textkit.v1"]
        .into_iter()
        .enumerate()
        .try_for_each(|(i, module)| record(&temp.join(i.to_string()), module));
    std::fs::remove_dir_all(temp).unwrap();
    result.unwrap();
}

#[test]
fn a_go_package_is_one_unit_and_a_file_sees_its_siblings_types() {
    let dir = std::env::temp_dir().join(format!("rust-anything go package {}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("go.mod"), "module example.com/demo\n\ngo 1.22\n").unwrap();
    std::fs::write(
        dir.join("types.go"),
        "package demo\n\ntype Point struct {\n    X int `json:\"x\"`\n    Y int `json:\"y\"`\n}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("api.go"),
        "package demo\n\nfunc Move(p Point, dx int) Point {\n    p.X += dx\n    return p\n}\n",
    )
    .unwrap();

    let report = rust_anything::analyze::analyze_lang(&dir, Lang::Go).unwrap();
    let ids: Vec<&str> = report.units.iter().map(|u| u.id.as_str()).collect();
    assert_eq!(
        ids,
        ["."],
        "one Go package is one unit, not one unit per file"
    );

    let outcome = bridge::bridge(&bridge::Options {
        root: &dir,
        unit: "api.go",
        kind: None,
        out: Some(dir.join("port")),
        name: Some("demo-rs".into()),
        force: false,
        keep: Vec::new(),
        lang: Some(Lang::Go),
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    assert!(
        outcome.exports.iter().any(|name| name == "Move"),
        "Move takes Point from types.go: {:?}",
        outcome.exports
    );

    let _ = std::fs::remove_dir_all(&dir);
}

fn record(root: &Path, module: &str) -> anyhow::Result<()> {
    std::fs::create_dir_all(root)?;
    std::fs::write(root.join("go.mod"), format!("module {module}\n\ngo 1.21\n"))?;
    std::fs::write(
        root.join("textkit.go"),
        "package textkit\n\nfunc Upper(s string) string { return s }\n",
    )?;
    let out = root.join("port");
    bridge::bridge(&bridge::Options {
        root,
        unit: "textkit.go",
        kind: None,
        out: Some(out.clone()),
        name: Some("textkit-rs".into()),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })?;
    let recording = harness::record(&harness::RecordOptions {
        crate_dir: &out,
        count: 2,
        inputs: None,
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })?;
    assert!(recording.cases > 0);
    assert_eq!(recording.errors, 0);
    Ok(())
}
