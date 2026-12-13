//! A Go unit is a package: a struct in `types.go` is visible to `api.go`, and a file the host
//! cannot build is not part of the package the go tool sees.

use std::path::PathBuf;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ra-go-structs-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_two_file_package_bridges_a_function_that_uses_the_other_files_struct() {
    let api =
        "package demo\n\nfunc Move(p Point, dx int) Point {\n    p.X += dx\n    return p\n}\n";
    let types =
        "package demo\n\ntype Point struct {\n    X int `json:\"x\"`\n    Y int `json:\"y\"`\n}\n";
    // Alone, the file cannot see Point, so the export stays in Go.
    let alone = rust_anything::lang::go::exports("api.go", api);
    assert!(alone[0].blocker.is_some(), "{:?}", alone[0].blocker);
    // With the package's other file, the port carries the struct.
    let together = rust_anything::lang::go::exports_with_sources("api.go", api, &[types]);
    let mv = together.iter().find(|f| f.name == "Move").expect("Move");
    assert_eq!(mv.blocker, None, "{:?}", mv.blocker);
    assert_eq!(mv.params[0].ts_type, "{ x: int; y: int }");
}

#[test]
fn a_defined_type_in_another_file_crosses_as_its_underlying_type() {
    let api = "package demo\n\nfunc Lookup(id ID) ID {\n    return id\n}\n";
    let types = "package demo\n\ntype ID string\n";
    // Alone, the name has no declaration and the export stays in Go.
    let alone = rust_anything::lang::go::exports("api.go", api);
    assert!(alone[0].blocker.is_some(), "{:?}", alone[0].blocker);
    // With `types.go`, the wire carries the underlying string, the wrapper keeps the name.
    let together = rust_anything::lang::go::exports_with_sources("api.go", api, &[types]);
    let lookup = together
        .iter()
        .find(|f| f.name == "Lookup")
        .expect("Lookup");
    assert_eq!(lookup.blocker, None, "{:?}", lookup.blocker);
    assert_eq!(lookup.params[0].ts_type, "string");
    assert_eq!(lookup.params[0].native_type.as_deref(), Some("ID"));
    assert_eq!(lookup.returns, "string");
}

#[test]
fn discover_skips_a_file_the_host_cannot_build() {
    let dir = scratch("discover");
    std::fs::write(dir.join("go.mod"), "module example.com/demo\n\ngo 1.22\n").unwrap();
    std::fs::write(
        dir.join("api.go"),
        "package demo\n\nfunc A() int { return 1 }\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("win_windows.go"),
        "//go:build windows\n\npackage demo\n\nfunc Win() int { return 1 }\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("gen.go"),
        "//go:build ignore\n\npackage main\n\nfunc main() {}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("linux.go"),
        "package demo\n\nfunc L() int { return 1 }\n",
    )
    .unwrap();
    let ws = rust_anything::lang::go::discover(&dir).unwrap();
    let paths: Vec<&str> = ws.files.iter().map(|f| f.path.as_str()).collect();
    assert!(paths.contains(&"api.go"));
    assert!(
        paths.contains(&"linux.go"),
        "a plain `linux.go` name is not a build suffix: {paths:?}"
    );
    assert!(!paths.contains(&"win_windows.go"), "{paths:?}");
    assert!(!paths.contains(&"gen.go"), "{paths:?}");
    assert_eq!(
        rust_anything::lang::go::host_applies("x.go", "//go:build linux\npackage x\n"),
        std::env::consts::OS == "linux"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
