mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use rust_anything::{bridge, gate, harness, process};

const VERIFIER: &str = "package scope

import (
\t\"errors\"
\t\"os\"
\t\"sync\"
)

var ErrRevoked = errors.New(\"scope revoked\")

type Scope struct {
\tName     string   `json:\"name\"`
\tPaths    []string `json:\"paths\"`
\tRevision int      `json:\"revision\"`
}

type Verifier struct {
\tmu       sync.Mutex
\tkey      string
\trevision int
\trevoked  map[string]bool
}

func NewVerifier(key string, revision int) (*Verifier, error) {
\tif key == \"\" {
\t\treturn nil, errors.New(\"empty key\")
\t}
\treturn &Verifier{key: key, revision: revision, revoked: map[string]bool{}}, nil
}

func VerifierFromEnv() (*Verifier, error) {
\treturn NewVerifier(EnvFromOS()[\"key\"], 1)
}

func EnvFromOS() map[string]string {
\treturn map[string]string{\"key\": os.Getenv(\"SCOPE_KEY\")}
}

type Limits struct {
\tMax  int
\tused int
}

func NewLimits(max int) *Limits { return &Limits{Max: max} }

func (l *Limits) Take(n int) bool {
\tl.used += n
\treturn l.used <= l.Max
}
";

const READ: &str = "package scope

import (
\t\"fmt\"
\t\"strings\"
)

func (v *Verifier) Read(token string) (Scope, error) {
\tv.mu.Lock()
\tdefer v.mu.Unlock()
\tname, rest, found := strings.Cut(token, \":\")
\tif !found {
\t\treturn Scope{}, fmt.Errorf(\"no name in %s\", token)
\t}
\tif v.revoked[name] {
\t\treturn Scope{}, ErrRevoked
\t}
\tv.revision++
\treturn Scope{Name: v.key + \"/\" + name, Paths: strings.Split(rest, \",\"), Revision: v.revision}, nil
}

func (v *Verifier) Revoke(name string) {
\tv.mu.Lock()
\tdefer v.mu.Unlock()
\tv.revoked[name] = true
}

func (v *Verifier) Len() int {
	v.mu.Lock()
	defer v.mu.Unlock()
	return len(v.revoked)
}

func (v *Verifier) Bump(by uint8) int {
\tv.mu.Lock()
\tdefer v.mu.Unlock()
\tv.revision += int(by)
\treturn v.revision
}
";

const VERIFIER_PORT: &str = "#![forbid(unsafe_code)]

use std::collections::HashSet;

/// Port of class `Verifier` (`scope/verifier.go:17`).
pub struct Verifier {
    key: String,
    revision: i64,
    revoked: HashSet<String>,
}

#[allow(clippy::len_without_is_empty)]
impl Verifier {
    pub fn new(key: String, revision: i64) -> Result<Self, String> {
        if key.is_empty() {
            return Err(\"empty key\".into());
        }
        Ok(Self {
            key,
            revision,
            revoked: HashSet::new(),
        })
    }

    pub fn read(&mut self, token: String) -> Result<serde_json::Value, String> {
        let Some((name, rest)) = token.split_once(':') else {
            return Err(format!(\"no name in {token}\"));
        };
        if self.revoked.contains(name) {
            return Err(\"scope revoked\".into());
        }
        self.revision = self.revision.wrapping_add(1);
        Ok(serde_json::json!({
            \"name\": format!(\"{}/{name}\", self.key),
            \"paths\": rest.split(',').collect::<Vec<_>>(),
            \"revision\": self.revision,
        }))
    }

    pub fn revoke(&mut self, name: String) {
        self.revoked.insert(name);
    }

    pub fn len(&self) -> i64 {
        self.revoked.len() as i64
    }

    pub fn bump(&mut self, by: i64) -> i64 {
        self.revision = self.revision.wrapping_add(by);
        self.revision
    }
}
";

const INPUTS: &str = r#"{"class":"Verifier","ctor":["key",7],"calls":[{"method":"Read","args":["repo:a,b"]},{"method":"Revoke","args":["repo"]},{"method":"Read","args":["repo:a"]},{"method":"Len","args":[]},{"method":"Bump","args":[3]},{"method":"Read","args":["other:"]}]}
{"class":"Verifier","ctor":["",7],"calls":[{"method":"Bump","args":[1]}]}
"#;

fn package(root: &Path, name: &str, files: &[(&str, &str)]) -> bridge::Outcome {
    std::fs::create_dir_all(root.join(name)).unwrap();
    std::fs::write(
        root.join("go.mod"),
        format!("module example.com/{name}\n\ngo 1.21\n"),
    )
    .unwrap();
    for (file, text) in files {
        std::fs::write(root.join(name).join(file), text).unwrap();
    }
    bridge::bridge(&bridge::Options {
        root,
        unit: &format!("{name}/"),
        kind: None,
        out: Some(root.join("port")),
        name: Some(format!("{name}-rs")),
        force: false,
        keep: Vec::new(),
        lang: None,
        batch: Vec::new(),
        as_json: Vec::new(),
        allocator: Default::default(),
    })
    .unwrap()
}

fn write_port(crate_dir: &Path, port: &str) {
    std::fs::write(crate_dir.join("src/port.rs"), port).unwrap();
    bridge::refresh(crate_dir).unwrap();
    harness::build(crate_dir).unwrap();
}

fn diff(crate_dir: &Path) -> harness::DiffOutcome {
    harness::diff(&harness::DiffOptions {
        crate_dir,
        module: None,
        ignore_key_order: false,
        float_tolerance: None,
        node_args: &[],
    })
    .unwrap()
}

fn go(dir: &Path, args: &[&str]) -> String {
    let run = process::output(
        Command::new("go")
            .args(args)
            .current_dir(dir)
            .env("GOWORK", "off")
            .env("GOFLAGS", "-mod=mod")
            .env("CGO_ENABLED", "1"),
        process::TESTS,
    )
    .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(run.status.success(), "{text}");
    text
}

#[test]
fn a_go_type_with_state_is_recorded_compared_and_gated() {
    let root = common::Scratch::unique("rust-anything-go-classes");
    let bridged = package(
        &root,
        "scope",
        &[("verifier.go", VERIFIER), ("read.go", READ)],
    );
    assert_eq!(bridged.exports, ["class Verifier"]);
    let kept: Vec<(&str, &str)> = bridged
        .kept
        .iter()
        .map(|j| (j.name.as_str(), j.reason.as_str()))
        .collect();
    assert_eq!(
        kept,
        [
            (
                "Limits",
                "class: has the exported field `Max`, which callers can read and write"
            ),
            (
                "VerifierFromEnv",
                "takes or returns a `*Verifier`, and in the port only `NewVerifier` makes one"
            ),
            (
                "EnvFromOS",
                "reads the environment (`os.Getenv`): the recording would hold this machine's value"
            ),
            ("NewLimits", "takes or returns a pointer (`*Limits`)"),
        ]
    );
    let advice = "`EnvFromOS` reads the environment. To port that code, export a function that \
                  takes the values as parameters, and let the code that reads them call it.";
    assert!(
        bridged.notes.iter().any(|note| note == advice),
        "{:?}",
        bridged.notes
    );
    if !common::have("go") {
        return;
    }

    let out = root.join("port");
    let inputs = root.join("inputs.jsonl");
    std::fs::write(&inputs, INPUTS).unwrap();
    write_port(&out, VERIFIER_PORT);
    let recorded = harness::record(&harness::RecordOptions {
        crate_dir: &out,
        count: 40,
        inputs: Some(&inputs),
        module: None,
        resolve_from: None,
        node_args: &[],
        sandbox: false,
    })
    .unwrap();
    let cases = std::fs::read_to_string(out.join("cases.jsonl")).unwrap();
    let mine: Vec<serde_json::Value> = common::without_sources(&cases)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .filter(|case: &serde_json::Value| {
            INPUTS.lines().any(|line| {
                let input: serde_json::Value = serde_json::from_str(line).unwrap();
                case["ctor"] == input["ctor"] && case["calls"] == input["calls"]
            })
        })
        .collect();
    assert_eq!(
        mine[0]["results"],
        serde_json::json!([
            { "ok": true },
            { "ok": { "name": "key/repo", "paths": ["a", "b"], "revision": 8 } },
            { "ok": null },
            { "error": "scope revoked", "sentinel": "ErrRevoked" },
            { "ok": 1 },
            { "ok": 11 },
            { "ok": { "name": "key/other", "paths": [""], "revision": 12 } },
        ]),
        "{cases}"
    );
    assert_eq!(
        mine[1]["results"],
        serde_json::json!([{ "error": "empty key" }])
    );

    let right = diff(&out);
    assert_eq!(right.passed, right.total, "{right:?}");
    assert_eq!(right.total, recorded.cases);
    let checked = gate::gate(&out, &[]).unwrap();
    assert!(checked.passed, "{}", gate::text(&checked));

    for (kept, forgotten) in [
        ("self.revoked.insert(name);", "let _ = name;"),
        (
            "self.revision = self.revision.wrapping_add(1);",
            "let _ = self.revision;",
        ),
    ] {
        assert!(VERIFIER_PORT.contains(kept));
        write_port(&out, &VERIFIER_PORT.replace(kept, forgotten));
        assert!(diff(&out).failed > 0, "{forgotten}");
    }
}

const CELL: &str = "package cell

import \"errors\"

var ErrFull = errors.New(\"full\")

var signal = make(chan bool, 1)

type Cell struct{ total int }

func NewCell(start int) *Cell { return &Cell{total: start} }

func (c *Cell) Add(n int) int {
\tc.total += n
\treturn c.total
}

func (c *Cell) Fill(names []string) ([]string, error) {
\tif len(names) > 2 {
\t\treturn nil, ErrFull
\t}
\treturn append([]string{\"first\"}, names...), nil
}

func (c *Cell) Fail(n int) int {
\tc.total += n
\tpanic(\"failed\")
}

func (c *Cell) Wait() bool { return <-signal }

func (c *Cell) Signal() bool {
\tsignal <- true
\treturn true
}

type Tag struct{ name string }

func NewTag(name string) Tag { return Tag{name} }

func (t Tag) Name() string { return t.name }

type Tally struct{ seen map[string]int }

func NewTally() *Tally { return &Tally{seen: map[string]int{}} }

func (t *Tally) Put(key string) int {
\tt.seen[key]++
\treturn t.seen[key]
}

func (t *Tally) Drop(key string) bool {
\t_, found := t.seen[key]
\tdelete(t.seen, key)
\treturn found
}

var live int

func Live() int { return live }
";

const CELL_PORT: &str = "#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

static LIVE: AtomicI64 = AtomicI64::new(0);
static SIGNAL: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());

/// Port of class `Cell`.
pub struct Cell {
    total: i64,
}

impl Drop for Cell {
    fn drop(&mut self) {
        LIVE.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Cell {
    pub fn new(start: i64) -> Self {
        LIVE.fetch_add(1, Ordering::SeqCst);
        Self { total: start }
    }

    pub fn add(&mut self, n: i64) -> i64 {
        self.total += n;
        self.total
    }

    pub fn fill(&self, names: Vec<Vec<u8>>) -> Result<Vec<Vec<u8>>, String> {
        if names.len() > 2 {
            return Err(\"full\".into());
        }
        let mut out = vec![b\"first\".to_vec()];
        out.extend(names);
        Ok(out)
    }

    pub fn fail(&mut self, n: i64) -> i64 {
        self.total += n;
        panic!(\"failed\")
    }

    pub fn wait(&self) -> bool {
        let (signalled, changed) = &SIGNAL;
        let guard = signalled.lock().unwrap();
        let limit = Duration::from_secs(30);
        *changed.wait_timeout_while(guard, limit, |s| !*s).unwrap().0
    }

    pub fn signal(&self) -> bool {
        let (signalled, changed) = &SIGNAL;
        *signalled.lock().unwrap() = true;
        changed.notify_all();
        true
    }
}

/// Port of class `Tag`.
pub struct Tag {
    name: String,
}

impl Tag {
    pub fn new(name: String) -> Self {
        Self { name }
    }

    pub fn name(&self) -> String {
        self.name.clone()
    }
}

/// Port of class `Tally`.
#[derive(Default)]
pub struct Tally {
    seen: HashMap<String, i64>,
}

impl Tally {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn put(&mut self, key: String) -> i64 {
        let seen = self.seen.entry(key).or_default();
        *seen += 1;
        *seen
    }

    pub fn drop(&mut self, key: String) -> bool {
        self.seen.remove(&key).is_some()
    }
}

pub fn live() -> i64 {
    LIVE.load(Ordering::SeqCst)
}
";

const APP: &str = "package main

import (
\t\"errors\"
\t\"fmt\"
\t\"runtime\"
\t\"runtime/pprof\"
\t\"strings\"
\t\"sync\"
\t\"time\"

\toriginal \"example.com/cell/cell\"
\tport \"rust-anything.local/cell_rs\"
)

type adder interface{ Add(n int) int }

var _ adder = (*original.Cell)(nil)
var _ adder = (*port.Cell)(nil)
var _ func(int) *port.Cell = port.NewCell
var _ func(string) port.Tag = port.NewTag

func check(good bool, what string, got ...any) {
\tif !good {
\t\tpanic(what + \": \" + fmt.Sprint(got...))
\t}
}

func panicked(run func()) (text string) {
\tdefer func() {
\t\tif r := recover(); r != nil {
\t\t\ttext = fmt.Sprint(r)
\t\t}
\t}()
\trun()
\treturn \"\"
}

func main() {
\twaiting, other := port.NewCell(1), port.NewCell(2)
\tdone := make(chan bool)
\tgo func() { done <- waiting.Wait() }()
\ttime.Sleep(200 * time.Millisecond)
\tthreads := pprof.Lookup(\"threadcreate\").Count()
\tvar all sync.WaitGroup
\tfor range [300]int{} {
\t\tall.Add(1)
\t\tgo func() {
\t\t\tdefer all.Done()
\t\t\twaiting.Add(0)
\t\t}()
\t}
\ttime.Sleep(200 * time.Millisecond)
\tthreads = pprof.Lookup(\"threadcreate\").Count() - threads
\tcheck(threads < 50, \"calls that wait for one value held a thread each\", threads)
\tother.Signal()
\tcheck(<-done, \"a call on one value held up a call on another\")

\ttext := panicked(func() { other.Fail(3) })
\tcheck(strings.Contains(text, \"failed\"), \"the panic of the port\", text)
\tcheck(other.Add(5) == 10, \"the value after a panic\")
\tcheck(waiting.Add(1) == 2, \"another value after a panic\")

\tnames, err := other.Fill([]string{\"a\", \"\\xff\"})
\tcheck(err == nil && len(names) == 3 && names[0] == \"first\" && names[2] == \"\\xff\", \"a list of strings\", names, err)
\tnames, err = other.Fill([]string{\"a\", \"b\", \"c\"})
\tcheck(names == nil && errors.Is(err, port.ErrFull) && err.Error() == \"full\", \"a sentinel error\", names, err)

\ttext = panicked(func() { var zero port.Cell; zero.Add(1) })
\tcheck(strings.Contains(text, \"on a value that its constructor did not make\"), \"a zero value\", text)

\tall.Wait()
\tfor range [20]int{} {
\t\tall.Add(1)
\t\tgo func() {
\t\t\tdefer all.Done()
\t\t\tfor range [200]int{} {
\t\t\t\twaiting.Add(1)
\t\t\t}
\t\t}()
\t}
\tall.Wait()
\tcheck(waiting.Add(0) == 4002, \"calls from twenty goroutines\", waiting.Add(0))

\ttag := port.NewTag(\"a\")
\tcopied := tag
\tcheck(tag.Name() == \"a\" && copied.Name() == \"a\", \"a type made by value\")

\ttally := port.NewTally()
\ttally.Put(\"a\")
\tcheck(tally.Put(\"a\") == 2 && port.NewTally().Put(\"a\") == 1, \"a constructor without parameters\")
\tcheck(tally.Drop(\"a\") && !tally.Drop(\"a\") && tally.Put(\"a\") == 1, \"a method named Drop\")

\tfor i := range [1000]int{} {
\t\tport.NewCell(i)
\t}
\tfor i := 0; port.Live() != 2 && i < 500; i++ {
\t\truntime.GC()
\t\ttime.Sleep(10 * time.Millisecond)
\t}
\tcheck(port.Live() == 2, \"values that Go dropped and Rust still has\", port.Live()-2)
\tcheck(waiting.Add(0) == 4002 && other.Add(0) == 10, \"values that Go still has\")
\tfmt.Println(\"all good\")
}
";

const NUMBERS_TEST: &str = "package cell

import (
\t\"encoding/json\"
\t\"strings\"
\t\"testing\"
)

func TestNumbers(t *testing.T) {
\traw, err := rustAnythingCall(\"Cell.new\", 1)
\tif err != nil {
\t\tt.Fatal(err)
\t}
\tvar number uint64
\tif err := json.Unmarshal(raw, &number); err != nil {
\t\tt.Fatal(err)
\t}
\tif _, err := rustAnythingCall(\"Cell.Add\", number, 1); err != nil {
\t\tt.Fatal(err)
\t}
\tfails := func(want, name string, args ...any) {
\t\tt.Helper()
\t\tif _, err := rustAnythingCall(name, args...); err == nil || !strings.Contains(err.Error(), want) {
\t\t\tt.Fatalf(\"%s%v: %v\", name, args, err)
\t\t}
\t}
\tfails(\"no live value has the number 999\", \"Cell.Add\", 999, 1)
\tfails(\"no live value has the number\", \"Tag.Name\", number)
\tfails(\"\", \"Cell.Add\", -1, 1)
\tfails(\"\", \"Cell.Add\", \"1\", 1)
\tfails(\"\", \"Cell.Add\")
\tif _, err := rustAnythingCall(\"rust_anything.drop\", number); err != nil {
\t\tt.Fatal(err)
\t}
\tfails(\"no live value has the number\", \"rust_anything.drop\", number)
\tfails(\"no live value has the number\", \"Cell.Add\", number, 1)
}
";

fn quoted(path: &Path) -> String {
    let path = path.display().to_string();
    format!("\"{}\"", path.replace('\\', "\\\\").replace('"', "\\\""))
}

#[test]
fn the_wrapper_of_a_go_type_keeps_values_apart_and_frees_them() {
    if !common::have("go") {
        return;
    }
    let root = common::Scratch::unique("rust-anything-go-cell");
    package(&root, "cell", &[("cell.go", CELL)]);
    let out: PathBuf = root.join("port");
    write_port(&out, CELL_PORT);

    std::fs::write(out.join("go/numbers_test.go"), NUMBERS_TEST).unwrap();
    go(
        &out.join("go"),
        &["test", "-count=1", "-run", "TestNumbers", "."],
    );

    let app = root.join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(
        app.join("go.mod"),
        format!(
            "module example.com/app\n\ngo 1.21\n\nrequire (\n\texample.com/cell v0.0.0\n\t\
             rust-anything.local/cell_rs v0.0.0\n)\n\nreplace example.com/cell => {}\n\n\
             replace rust-anything.local/cell_rs => {}\n",
            quoted(&root),
            quoted(&out.join("go"))
        ),
    )
    .unwrap();
    std::fs::write(app.join("main.go"), APP).unwrap();
    let text = go(&app, &["run", "."]);
    assert!(text.contains("all good"), "{text}");
}
