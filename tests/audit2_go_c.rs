//! Two Go struct-tag defects: a field tagged `json:",string"` crosses the wire as a
//! string, and two fields with one JSON name are both dropped by encoding/json.

use rust_anything::lang::go::{exports, struct_fields};

const STRING_OPTION: &str = "package p

type Payload struct {
\tN int64 `json:\"n,string\"`
}

func Read(p Payload) int64 { return p.N }
";

#[test]
fn a_json_string_tagged_field_is_not_bridged_as_a_number() {
    let functions = exports("p.go", STRING_OPTION);
    let read = functions
        .iter()
        .find(|f| f.name == "Read")
        .expect("Read is exported");
    let reason = read.blocker.as_deref().unwrap_or("");
    assert!(
        reason.contains(",string"),
        "the blocker must name the tag option, got: {reason}"
    );
    assert!(
        reason.contains("`N`") && reason.contains(",string"),
        "the blocker must name the field and the tag option, got: {reason}"
    );
    assert!(
        struct_fields(&[STRING_OPTION.to_string()], "Payload").is_none(),
        "the native fields must not be generated when the JSON type differs"
    );
}

const DUPLICATE_NAME: &str = "package p

type Pair struct {
\tA int `json:\"x\"`
\tB int `json:\"x\"`
}

func Read(p Pair) int { return p.A }
";

#[test]
fn two_fields_with_the_same_json_name_are_not_bridged() {
    let functions = exports("p.go", DUPLICATE_NAME);
    let read = functions
        .iter()
        .find(|f| f.name == "Read")
        .expect("Read is exported");
    let reason = read.blocker.as_deref().unwrap_or("");
    assert!(
        reason.contains("JSON name") || reason.contains("json:\"x\""),
        "the blocker must name the shared JSON key, got: {reason}"
    );
    assert!(
        struct_fields(&[DUPLICATE_NAME.to_string()], "Pair").is_none(),
        "the native fields must not be generated for a struct encoding/json empties"
    );
}

const PLAIN: &str = "package p

type Point struct {
\tX int `json:\"x,omitempty\"`
\tY int
}

func Move(p Point) int { return p.X + p.Y }
";

#[test]
fn a_plain_tagged_struct_still_bridges() {
    let functions = exports("p.go", PLAIN);
    let moved = functions
        .iter()
        .find(|f| f.name == "Move")
        .expect("Move is exported");
    assert_eq!(moved.blocker, None);
    assert!(struct_fields(&[PLAIN.to_string()], "Point").is_some());
}
