use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;

const NOT_FOUND: [&str; 5] = [
    "no such file",
    "enoent",
    "cannot find the file",
    "cannot find the path",
    "failed to open stream",
];

/// The path named by a JVM/.NET/PowerShell missing-file diagnostic, if the diagnostic has the
/// structure those runtimes use. JVM names the file after a dotted `NoSuchFileException:` (an
/// optional reason follows a colon); .NET and PowerShell put it in quotes after their phrase.
/// Anything else (a filename that merely contains such words) is left to the generic scan.
fn named_after_phrase(line: &str) -> Option<String> {
    // The phrases are ASCII; a full Unicode lowercase can change byte lengths and make the
    // offset below land inside a character.
    let lower = line.to_ascii_lowercase();
    const JVM: &str = "nosuchfileexception";
    let mut from = 0;
    while let Some(found) = lower[from..].find(JVM) {
        let at = from + found;
        from = at + JVM.len();
        if at == 0 || !lower[..at].ends_with('.') {
            continue;
        }
        let rest = &line[at + JVM.len()..];
        let Some((_, after)) = rest.split_once(':') else {
            continue;
        };
        let mut name = after.trim();
        // `config: No such file or directory`: a reason follows the filename's own colon.
        let after_lower = name.to_ascii_lowercase();
        if let Some(cut) = NOT_FOUND
            .iter()
            .filter_map(|phrase| after_lower.find(phrase))
            .min()
            && name[..cut].ends_with(": ")
        {
            name = name[..cut - 2].trim();
        }
        if !name.is_empty()
            && let Some(path) = as_path(name)
        {
            return Some(path);
        }
        break;
    }
    for phrase in [
        "could not find file",
        "could not find a part",
        "cannot find path",
    ] {
        let Some(at) = lower.find(phrase) else {
            continue;
        };
        let rest = &line[at + phrase.len()..];
        if let Some((inner, _)) = quoted_token(rest)
            && let Some(path) = as_path(inner.trim())
        {
            return Some(path);
        }
    }
    None
}

/// The first `'...'`, `"..."` or `` `...` `` token in `text`, whatever its content.
fn quoted_token(text: &str) -> Option<(&str, &str)> {
    let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    let mut at = 0;
    while let Some(found) = text[at..].find(['\'', '"', '`']) {
        let open = at + found;
        at = open + 1;
        if word(text[..open].chars().next_back()) {
            continue;
        }
        let quote = &text[open..at];
        let close = text[at..]
            .match_indices(quote)
            .map(|(i, _)| at + i)
            .find(|close| !word(text[close + 1..].chars().next()));
        let Some(close) = close else {
            continue;
        };
        return Some((&text[at..close], &text[close + 1..]));
    }
    None
}

const SHOWN: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FreshMissing {
    pub cases: Vec<String>,
    pub paths: Vec<String>,
    pub fresh: Vec<String>,
}

pub(crate) struct Failed<'a> {
    pub(crate) name: &'a str,
    pub(crate) error: &'a str,
    pub(crate) held: Vec<&'a Path>,
}

pub(crate) fn find<'a>(
    repo: &Path,
    run: &[String],
    failed: impl IntoIterator<Item = Failed<'a>>,
) -> Option<FreshMissing> {
    let mut cases = Vec::new();
    let mut paths = BTreeSet::new();
    for case in failed {
        let named: Vec<String> = named_paths(case.error, run)
            .into_iter()
            .filter(|path| repo.join(path).exists())
            .filter(|path| {
                !case.held.iter().any(|held| {
                    held.starts_with(path)
                        || (held.file_name().is_some() && Path::new(path).starts_with(held))
                })
            })
            .collect();
        if !named.is_empty() {
            cases.push(case.name.to_string());
            paths.extend(named);
        }
    }
    if cases.is_empty() {
        return None;
    }
    let fresh: BTreeSet<String> = paths
        .iter()
        .filter_map(|path| path.split('/').next())
        .map(str::to_string)
        .collect();
    Some(FreshMissing {
        cases,
        paths: paths.into_iter().collect(),
        fresh: fresh.into_iter().collect(),
    })
}

fn named_paths(error: &str, run: &[String]) -> BTreeSet<String> {
    let mut own: BTreeSet<String> = program(run)
        .iter()
        .filter_map(|word| Path::new(word).file_name()?.to_str())
        .map(str::to_string)
        .collect();
    let (usage, lines): (Vec<&str>, Vec<&str>) = error
        .lines()
        .partition(|line| line.trim_start().to_lowercase().starts_with("usage"));
    own.extend(
        usage
            .iter()
            .flat_map(|line| words(line))
            .map(str::to_string),
    );
    let mut found = BTreeSet::new();
    for line in lines {
        let lower = line.to_ascii_lowercase();
        if let Some(path) = named_after_phrase(line)
            && !own.contains(path.as_str())
        {
            found.insert(path);
        }
        let not_found = NOT_FOUND.iter().any(|phrase| lower.contains(phrase));
        // The .NET/PowerShell phrases hold ordinary words (`could not find file`); on a line
        // that uses one, those words are not filenames. A line without such a phrase keeps
        // the generic scan, where a file may legitimately be named `file` or `path`.
        let phrase_words: Vec<&str> = [
            "could not find file",
            "could not find a part",
            "cannot find path",
        ]
        .iter()
        .filter(|phrase| lower.contains(*phrase))
        .flat_map(|phrase| phrase.split(' '))
        .collect();
        for word in quoted(line).into_iter().chain(words(line)) {
            if let Some(path) = as_path(word)
                && ((not_found && !phrase_words.contains(&path.as_str()))
                    || path.contains('/')
                    || path.contains('.'))
                && !own.contains(path.as_str())
            {
                found.insert(path);
            }
        }
    }
    found
}

const INTERPRETERS: [&str; 17] = [
    "python",
    "pypy",
    "node",
    "nodejs",
    "deno",
    "bun",
    "ruby",
    "php",
    "perl",
    "java",
    "sh",
    "bash",
    "zsh",
    "dash",
    "pwsh",
    "powershell",
    "tsx",
];

const SCRIPTS: [&str; 14] = [
    "py", "js", "mjs", "cjs", "ts", "mts", "cts", "tsx", "rb", "php", "go", "jar", "sh", "ps1",
];

fn program(run: &[String]) -> &[String] {
    let name = run
        .first()
        .and_then(|word| Path::new(word).file_name()?.to_str())
        .map(str::to_lowercase)
        .unwrap_or_default();
    let name = name
        .strip_suffix(".exe")
        .unwrap_or(&name)
        .trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    if !INTERPRETERS.contains(&name) {
        let script = run.iter().skip(1).position(|word| {
            let ending = Path::new(word).extension().and_then(|e| e.to_str());
            ending.is_some_and(|e| SCRIPTS.contains(&e))
        });
        return &run[..script.map_or(run.len().min(1), |at| at + 2)];
    }
    let script = run
        .iter()
        .skip(1)
        .position(|word| !word.starts_with('-'))
        .map_or(run.len(), |at| at + 2);
    &run[..script]
}

fn quoted(line: &str) -> Vec<&str> {
    let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(found) = line[at..].find(['\'', '"', '`']) {
        let open = at + found;
        at = open + 1;
        if word(line[..open].chars().next_back()) {
            continue;
        }
        let quote = &line[open..at];
        let close = line[at..]
            .match_indices(quote)
            .map(|(i, _)| at + i)
            .find(|close| !word(line[close + 1..].chars().next()));
        let Some(close) = close else {
            continue;
        };
        let inner = &line[at..close];
        if inner.contains(' ') && inner.contains(['/', '\\', '.']) {
            out.push(inner);
        }
        at = close + 1;
    }
    out
}

fn words(line: &str) -> impl Iterator<Item = &str> {
    line.split(|c: char| c.is_whitespace() || "\"'`(){}<>,;=|".contains(c))
        .filter(|word| !word.is_empty())
}

fn as_path(word: &str) -> Option<String> {
    let word = word.replace('\\', "/");
    if word.starts_with("[REPO]") {
        return None;
    }
    let word = word
        .strip_prefix("[CWD]/")
        .unwrap_or(&word)
        .trim_start_matches('[')
        .trim_end_matches([':', '.', '!', '?', ']', '/']);
    let source_place = word
        .split_once(':')
        .is_some_and(|(_, rest)| rest.starts_with(|c: char| c.is_ascii_digit()));
    if source_place {
        return None;
    }
    let path = Path::new(word);
    let parts: Option<PathBuf> = path
        .components()
        .filter(|part| *part != Component::CurDir)
        .map(|part| matches!(part, Component::Normal(_)).then_some(part))
        .collect();
    let parts = parts.filter(|path| path.file_name().is_some())?;
    Some(parts.to_str()?.replace('\\', "/"))
}

pub fn warning(missing: &FreshMissing) -> String {
    let more = missing.paths.len().saturating_sub(SHOWN);
    let mut paths = missing.paths[..missing.paths.len() - more].join(", ");
    if more > 0 {
        paths += &format!(" and {more} more");
    }
    let flags: Vec<String> = missing
        .fresh
        .iter()
        .map(|path| format!("--fresh {}", crate::app::cli_arg(path)))
        .collect();
    let count = missing.cases.len();
    let (cases, errors) = if count == 1 {
        ("case", "an error that names")
    } else {
        ("cases", "errors that name")
    };
    format!(
        "Warning: {count} {cases} failed with {errors} a path in the repository ({paths}), and --fresh was not given: each case runs in its own folder without the repository's files, so the recording may hold the app failing to open them. Record again with the same command plus `{}`, before the `--`.",
        flags.join(" ")
    )
}

pub fn failed_examples_note(failed: &[String], missing: Option<&FreshMissing>) -> Option<String> {
    let rest: Vec<&str> = failed
        .iter()
        .filter(|name| missing.is_none_or(|m| !m.cases.contains(name)))
        .map(String::as_str)
        .collect();
    if rest.is_empty() {
        return None;
    }
    let examples = if rest.len() == 1 {
        "example"
    } else {
        "examples"
    };
    Some(format!(
        "{} documented {examples} failed in the recording: {}. That is right if the docs show a failure. If not, the app may need files of the repository: record again with `--fresh <path>`.",
        rest.len(),
        rest.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(error: &str) -> Vec<String> {
        let run = ["python3".to_string(), "bin/stock.py".to_string()];
        named_paths(error, &run).into_iter().collect()
    }

    #[test]
    fn paths_are_read_out_of_the_errors_of_each_runtime() {
        for (error, path) in [
            (
                "FileNotFoundError: [Errno 2] No such file or directory: 'data/items.dat'",
                "data/items.dat",
            ),
            (
                "Error: ENOENT: no such file or directory, open '[CWD]/data/items.dat'",
                "data/items.dat",
            ),
            ("cat: config.txt: No such file or directory", "config.txt"),
            ("open ./data: no such file or directory", "data"),
            ("cannot read [CWD]\\data\\items.dat.", "data/items.dat"),
            (
                "FileNotFoundError: [Errno 2] No such file or directory: 'my data/items.dat'",
                "my data/items.dat",
            ),
        ] {
            assert!(
                named(error).contains(&path.to_string()),
                "{error}: {:?}",
                named(error)
            );
        }
    }

    #[test]
    fn program_names_source_places_and_bare_words_are_not_missing_files() {
        for error in [
            "usage: cli.py [-h] verb\ncli.py: error: invalid choice: 'data'",
            "stock.py: error: bad verb",
            "  File \"[REPO]/lib/store.py\", line 4, in <module>",
            "main.c:12: assertion failed",
            "unknown command data",
            "../up.txt and /etc/hosts are refused",
        ] {
            assert_eq!(named(error), Vec::<String>::new(), "{error}");
        }
    }

    #[test]
    fn an_argument_of_the_app_can_be_the_missing_file() {
        let run = |words: &[&str]| words.iter().map(|w| w.to_string()).collect::<Vec<_>>();
        let error = "app.py: config.json: No such file or directory";
        let python = run(&["python3", "-u", "app.py", "config.json"]);
        let found = named_paths(error, &python);
        assert!(found.contains("config.json") && !found.contains("app.py"));
        let launched = run(&["uv", "run", "app.py", "config.json"]);
        let found = named_paths(error, &launched);
        assert!(found.contains("config.json") && !found.contains("app.py"));
        let own = run(&["bin/tool", "config.json"]);
        assert!(named_paths("tool: config.json: not found", &own).contains("config.json"));
    }

    #[test]
    fn the_text_between_two_quoted_paths_is_not_a_path() {
        for line in [
            "cannot copy 'my data/a.txt' to nowhere/b.txt or 'my data/c.txt'",
            "can't copy 'my data/a.txt' to nowhere/b.txt or 'my data/c.txt'",
        ] {
            assert_eq!(quoted(line), ["my data/a.txt", "my data/c.txt"], "{line}");
        }
        assert_eq!(quoted("open 'bob's data/a.txt'"), ["bob's data/a.txt"]);
    }

    #[test]
    fn a_bare_file_missing_is_named_by_jvm_dotnet_and_powershell_errors() {
        let run = |words: &[&str]| words.iter().map(|w| w.to_string()).collect::<Vec<_>>();
        for (words, error, path) in [
            (
                run(&["java", "-cp", "app", "App"]),
                "Exception in thread \"main\" java.nio.file.NoSuchFileException: config",
                "config",
            ),
            (
                run(&["dotnet", "run"]),
                "Unhandled exception. System.IO.FileNotFoundException: Could not find file 'config'.",
                "config",
            ),
            (
                run(&["dotnet", "run"]),
                "Unhandled exception. System.IO.DirectoryNotFoundException: Could not find a part of the path 'config'.",
                "config",
            ),
            (
                run(&["pwsh", "-File", "script.ps1"]),
                "Get-Content : Cannot find path 'config' because it does not exist.",
                "config",
            ),
        ] {
            let found = named_paths(error, &words);
            assert!(
                found.contains(path),
                "{error}: path {path} not named in {found:?}"
            );
        }
    }

    #[test]
    fn a_file_the_case_had_is_not_missing() {
        let repo = std::env::temp_dir().join(format!("ra-fresh-missing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&repo);
        std::fs::create_dir_all(repo.join("data")).unwrap();
        std::fs::write(repo.join("data/a.txt"), "a").unwrap();
        let find = |held: Vec<&Path>| {
            find(
                &repo,
                &[],
                [Failed {
                    name: "one",
                    error: "data/a.txt: bad line, nowhere/b.txt",
                    held,
                }],
            )
        };
        let without = find(Vec::new());
        let with = find(vec![Path::new("data/a.txt")]);
        let folder = find(vec![Path::new("data")]);
        let whole = ["", "."].map(|all| find(vec![Path::new(all)]));
        std::fs::remove_dir_all(&repo).unwrap();
        assert_eq!(without.unwrap().paths, ["data/a.txt"]);
        assert_eq!(with, None);
        assert_eq!(folder, None);
        assert!(whole.iter().all(Option::is_some), "{whole:?}");
    }

    #[test]
    fn only_the_named_path_is_taken_from_jvm_dotnet_and_powershell_errors() {
        for error in [
            "\u{130}\u{130}: Could not find file 'config'.",
            "Exception in thread \"main\" java.nio.file.NoSuchFileException: config",
            "System.IO.FileNotFoundException: Could not find file 'config'.",
            "System.IO.DirectoryNotFoundException: Could not find a part of the path 'config'.",
            "Get-Content : Cannot find path 'config' because it does not exist.",
        ] {
            let got = named_paths(error, &["app".to_string()]);
            assert!(got.contains("config"), "{error}: {got:?}");
            assert!(
                !got.contains("file") && !got.contains("path"),
                "{error}: {got:?}"
            );
        }
    }

    #[test]
    fn a_dotted_path_after_a_named_phrase_is_still_read() {
        let got = named_paths("Could not find file data/items.dat", &["app".to_string()]);
        assert!(got.contains("data/items.dat"), "{got:?}");
    }

    #[test]
    fn a_jvm_missing_file_with_spaces_is_named_in_full() {
        let got = named_paths(
            "Exception in thread \"main\" java.nio.file.NoSuchFileException: my config",
            &["app".to_string()],
        );
        assert!(got.contains("my config"), "{got:?}");
        assert!(!got.contains("my"), "{got:?}");
    }

    #[test]
    fn a_file_named_nosuchfileexception_keeps_the_generic_handling() {
        let got = named_paths(
            "cat: nosuchfileexception: No such file or directory",
            &["x".to_string()],
        );
        assert!(got.contains("nosuchfileexception"), "{got:?}");
    }
    #[test]
    fn a_jvm_reason_after_the_filename_is_not_part_of_the_name() {
        let got = named_paths(
            "Exception in thread \"main\" java.nio.file.NoSuchFileException: config: No such file or directory",
            &["app".to_string()],
        );
        assert!(got.contains("config"), "{got:?}");
        assert!(!got.iter().any(|p| p.contains("No such file")), "{got:?}");
    }

    #[test]
    fn a_filename_holding_a_phrase_keeps_the_generic_handling() {
        let got = named_paths(
            "tool: could not find file data: No such file or directory",
            &["x".to_string()],
        );
        assert!(got.contains("data"), "{got:?}");
        assert!(!got.contains("file") && !got.contains("path"), "{got:?}");
    }

    #[test]
    fn a_jvm_filename_with_a_colon_is_not_cut_without_a_reason_separator() {
        let got = named_paths(
            "Exception in thread \"main\" java.nio.file.NoSuchFileException: config:enoent",
            &["app".to_string()],
        );
        assert!(got.contains("config:enoent"), "{got:?}");
        assert!(!got.contains("config"), "{got:?}");
    }

    #[test]
    fn a_generic_file_named_file_or_path_is_still_reported() {
        for name in ["file", "path"] {
            let error = format!("cat: {name}: No such file or directory");
            let got = named_paths(&error, &["x".to_string()]);
            assert!(got.contains(name), "{error}: {got:?}");
        }
    }
}
