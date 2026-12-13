# Batch 2026-12: eighteen audited fixes

Two batches of fixes to `rust-anything`, found by audit, proven with a repro,
and guarded by a test in the same commit. This folder is the record: what was
wrong, how it was shown, what changed, and how to check it again.

- Sixteen branches, one per issue or fix area, each cut from `bce03024` so it
  can open its own pull request against `main`.
- First batch: `pr/2242-kotlin`, `pr/2241-csharp`, `pr/2240-swift`,
  `pr/2293-jvm-effects`, `pr/2235-brief`, `pr/2296-powershell`,
  `pr/docs-how-it-works`, `pr/2236-cases-help`.
- Second batch: `pr/python-errors`, `pr/c-safety`, `pr/go-package`,
  `pr/java-exports`, `pr/effects-imports`, `pr/php-maps`, `pr/shadow-journal`,
  `pr/batch-record`.

## Method

1. **Audit, not guessing.** Six agents read one area each (wire, errors, C, Go,
   JVM, effects), then two more (Ruby/PHP, shadow/record). Each had to run the
   bug, not describe it. A claim without a command is not in this record.
2. **One spec.** `rust-anything-spec.md` (batch 1) and
   `rust-anything-tasks-b2.md` (batch 2) fixed the reason strings, the doc
   wording and the acceptance command before any code changed.
3. **File-disjoint cards.** Every card owned its files. `Cargo.toml`, the
   lockfile, `.github/` and `target/` were off limits. Sibling cards never
   edited the same file.
4. **Flat waves.** Six cards ran together, then the integrator read the delta,
   ran the combined tests, and only then opened the next wave.
5. **Verify the claim.** An agent report is a claim. The diff and the command
   exit code decide. Two claims were rejected during integration: a Python
   printer regression (`reason` instead of `function_reason`) and a too-broad
   import expansion that leaked a function-local alias into other functions.
   Both were fixed before the commit.
6. **One branch per issue.** The work was split after review. Every branch is
   cut from `main` at `bce03024`, so no pull request stacks on another and each
   one can merge alone. The focused tests below run on the branch that owns the
   fix.

## The issues

Severity: **A** silent wrong result or ABI break, **B** wrong verdict or false
pass, **C** contract/doc mismatch.

| # | Issue | Sev | Evidence that proved it | Branch |
| --- | --- | --- | --- | --- |
| 1 | Python port raised `ValueError` for the unit's own exception class; a builtin-named class passed `diff` as exact | A/B | `diff`: `expected ParseError, got ValueError`; `2/2 cases match` with `builtins.TypeError` | `pr/python-errors` |
| 2 | Python exception arguments dropped, `diff` still exact | A | `e.args ('negative', -2)` vs `('(negative, -2)',)` | `pr/python-errors` |
| 3 | C packed struct bridged with natural layout | A | `cc` sizeof 5/offset 1 vs generated 8/4 | `pr/c-safety` |
| 4 | C struct name defined twice: wrong layout silently chosen | A | 4-byte `Item` ported as 16-byte `Item` | `pr/c-safety` |
| 5 | C `char **` out-param resolved against the first string | A | 235/235 cases threw, 67 SIGSEGV | `pr/c-safety` |
| 6 | Go package split per file; cross-file struct refused | A | `Move` refused; analyze showed two units | `pr/go-package` |
| 7 | Go build tags ignored: `_windows.go` offered on linux | B | `analyze` listed it ready | `pr/go-package` |
| 8 | Go `type ID string` refused with a false reason | B | `not declared in this file`, though it is | `pr/go-package` |
| 9 | Java records/interfaces/enums/nested statics export nothing | A | `exports no functions` for each | `pr/java-exports` |
| 10 | Java `import static System.getenv` hides environment/clock | A | bridge ported `e` and `c` | `pr/effects-imports` |
| 11 | Kotlin `import ... as R` hides randomness | A | `r1` bridged; analyze counted 2, not 3 | `pr/effects-imports` |
| 12 | Python aliased import: analyze flags, bridge ports | A/B | analyze lines 9,12; bridge ported `env2` | `pr/effects-imports` |
| 13 | Ruby `$global` bridged, wrapper drops it | A | `$counter` absent from wrapper | `pr/effects-imports` |
| 14 | PHP `array<int,int>` carried as `Vec`, keyed array fails to decode | A | serde `invalid type: map, expected a sequence` | `pr/php-maps` |
| 15 | PHP `func_get_args()` silently ported as fixed arity | A | 6 vs 3 for `add_all(1,2,3)` | `pr/php-maps` |
| 16 | Shadow journal not readable by `record --inputs` | C | exit 2 `unknown field expected` | `pr/shadow-journal` |
| 17 | Ruby `Hash{Symbol => Integer}` doc promised support; code refuses | C | bridge refuses every Symbol | `pr/php-maps` |
| 18 | `serde_json::Value` doc said values cross as they are; marker objects revive | C | node got `7n`, `Date`, `-0` for plain objects | `pr/batch-record` |

## Checks

Run on each branch at its own tip. All sixteen branches pass the library suite;
the focused binaries pass on the branch that owns the fix:

```console
$ cargo test --lib                       # green on all sixteen branches
$ cargo test --test unobserved_effects   # 36 passed (pr/2293-jvm-effects, pr/effects-imports)
$ cargo test --test effects              # 10 passed (pr/2293-jvm-effects, pr/effects-imports)
$ cargo test --test error_classes_jvm_php_ruby_cs # 11 passed (pr/python-errors, pr/php-maps)
$ cargo test --test recording            # 34 passed (pr/python-errors, pr/shadow-journal)
$ cargo test --test fuzz                 # 18 passed (pr/shadow-journal)
$ cargo test --test c_structs            #  3 passed (pr/c-safety)
$ cargo test --test c_pointers           #  1 passed (pr/c-safety)
$ cargo test --test go_structs           #  3 passed (pr/go-package)
$ cargo test --test go_module_paths      #  2 passed (pr/go-package)
$ cargo test --test java_exports         #  5 passed (pr/java-exports)
$ cargo test --test php_record_autoload  #  2 passed (pr/php-maps)
$ cargo test --test skill                # 17 passed (pr/docs-how-it-works, pr/batch-record)
$ cargo test --test tools                # 13 passed (pr/2236-cases-help)
$ cargo test --test cli_help             #  5 passed (pr/2236-cases-help)
$ cargo test --test types_doc            #  2 passed (pr/2241-csharp, pr/2242-kotlin, pr/batch-record)
$ cargo test --test powershell           #  6 passed (pr/2296-powershell)
$ cargo test --test swift                #  6 passed (pr/2240-swift)
```

The repros for each issue are in the commit message and in the audit reports
that produced them. The tests are narrow on purpose: each one fails without its
fix and names the bug in its assertion message.

## What is not in this batch

These were seen during the audit and are left open, on purpose:

- C: old-style (K&R) definitions lose their parameters; the honest fix is a
  refusal, not support (`src/lang/c.rs`, lower priority, obsolete C).
- Go: `uint`, `uint64` and `uintptr` underlying types stay refused, because the
  port width cannot be seen through the name and `i64` would truncate.
- Effects: a Python import inside one function is resolved for `bridge` by the
  Python front end, but the shared scan in `effects.rs` only expands module-level
  imports. The two agree for module imports; a function-local alias is a known
  gap.
- No Rust toolchain was available for Kotlin, Java runtime calls, Go or PHP, so
  those fixes are proven by generated source and unit tests, not by running the
  target language.

## How to check

```console
$ git clone https://github.com/Bindles/rust-anything.git
$ cd rust-anything
$ git checkout pr/effects-imports     # or the branch for the fix you want
$ cargo test --lib
```

The site page `docs/project/batch-2026-12` is the short version of this file.
