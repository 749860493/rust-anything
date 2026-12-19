mod common;

use std::process::Command;

use rust_anything::{bridge, harness, process};

const SOURCE: &str = r#"package maps

type UserID string

func Plain(values map[string]int) map[string]int { return values }

func Defined(values map[UserID]int) map[UserID]int { return values }

func PlainNested(values map[string]map[string]int) map[string]map[string]int { return values }

func Nested(values map[UserID]map[string]int) map[UserID]map[string]int { return values }
"#;

const PORT: &str = r#"#![forbid(unsafe_code)]

use std::collections::HashMap;

pub fn plain(values: HashMap<String, i64>) -> Result<HashMap<String, i64>, String> {
    Ok(values)
}

pub fn defined(values: HashMap<String, i64>) -> Result<HashMap<String, i64>, String> {
    Ok(values)
}

pub fn plain_nested(
    values: HashMap<String, HashMap<String, i64>>,
) -> Result<HashMap<String, HashMap<String, i64>>, String> {
    Ok(values)
}

pub fn nested(
    values: HashMap<String, HashMap<String, i64>>,
) -> Result<HashMap<String, HashMap<String, i64>>, String> {
    Ok(values)
}
"#;

const GO_TEST: &str = r#"package maps

import (
	"reflect"
	"testing"
)

func TestNilAndEmptyMaps(t *testing.T) {
	plainSlice := []string{"unchanged"}
	if got := rustAnythingEncode(plainSlice); reflect.ValueOf(got).Pointer() != reflect.ValueOf(plainSlice).Pointer() {
		t.Fatalf("rustAnythingEncode copied a plain []string")
	}
	nestedArray := rustAnythingEncode([][1]map[string]int{{nil}}).([]any)[0].([]any)
	if values := nestedArray[0].(map[string]any); values == nil || len(values) != 0 {
		t.Fatalf("nested array nil map = %#v, want a non-nil empty map", values)
	}

	plainNil := Plain(nil)
	plainEmpty := Plain(map[string]int{})
	definedNil := Defined(nil)
	definedEmpty := Defined(map[UserID]int{})
	for name, values := range map[string]any{
		"Plain(nil)":    plainNil,
		"Plain(empty)":  plainEmpty,
		"Defined(nil)":  definedNil,
		"Defined(empty)": definedEmpty,
	} {
		switch values := values.(type) {
		case map[string]int:
			if values == nil || len(values) != 0 {
				t.Fatalf("%s = %#v, want a non-nil empty map", name, values)
			}
		case map[UserID]int:
			if values == nil || len(values) != 0 {
				t.Fatalf("%s = %#v, want a non-nil empty map", name, values)
			}
		}
	}
	for name, values := range map[string]map[string]int{
		"PlainNested": PlainNested(map[string]map[string]int{"x": nil})["x"],
		"Nested":      Nested(map[UserID]map[string]int{"x": nil})["x"],
	} {
		if values == nil || len(values) != 0 {
			t.Fatalf("%s nested nil map = %#v, want a non-nil empty map", name, values)
		}
	}
}
"#;

#[test]
fn nil_and_empty_string_key_maps_cross_the_go_bridge_as_empty_maps() {
    if !common::have("go") {
        return;
    }
    let root = common::Scratch::unique("rust-anything-go-maps");
    std::fs::write(root.join("go.mod"), "module example.com/maps\n\ngo 1.21\n").unwrap();
    std::fs::write(root.join("maps.go"), SOURCE).unwrap();
    let out = root.join("port");
    bridge::bridge(&bridge::Options {
        root: &root,
        unit: "maps.go",
        kind: None,
        out: Some(out.clone()),
        name: Some("maps-rs".into()),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap();
    std::fs::write(out.join("src/port.rs"), PORT).unwrap();
    bridge::refresh(&out).unwrap();
    harness::build(&out).unwrap();
    std::fs::write(out.join("go/maps_test.go"), GO_TEST).unwrap();
    let result = process::output(
        Command::new("go")
            .args(["test", "-v", "."])
            .current_dir(out.join("go"))
            .env("GOTOOLCHAIN", "local")
            .env("GOWORK", "off")
            .env("CGO_ENABLED", "1"),
        process::TESTS,
    )
    .unwrap();
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
