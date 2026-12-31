---
title: Claude Code skill for porting code to Rust
description: A free Claude Code plugin that ports code to Rust and checks it against the original. Two lines to install, and measured with and without the skill.
---

# Claude Code skill for porting code to Rust

**Rust Anything is a free Claude Code plugin that ports your code to Rust and checks the result against the original.** Claude writes the Rust. The tool records what your old program really answers, replays the same calls on the new one and shows every difference. It is open source under the MIT license and needs no account.

## Install

```sh
npm install -g rust-anything     # or: cargo install rust-anything
claude plugin install rust-anything --marketplace erkamyaman/rust-anything
```

The first line is the program that records and compares. The second is the plugin, with the skill and the tools for Claude (Claude Code 2.1.292 or newer). Start Claude Code in your project and ask:

```text
Port src/search.ts to Rust. Show me the plan first.
```

The skill loads by itself when you ask for a port, a rewrite or a migration. To call it by name, type `/rust-anything:rust-anything`.

## Does it help? The same job, with and without it {#does-it-help}

We asked Claude Code to port the command of npm's [semver](https://github.com/npm/node-semver) to Rust, about 2,500 lines of JavaScript, with nobody there to answer questions. Then we ran each port and the original on 4,000 command lines that Claude had never seen. Every port matched. **Claude can port a small program by itself.**

The difference is what stays in your project. A script broke each finished port in 20 small ways, one at a time, each enough to change an answer. Then we ran every check that Claude had left behind:

| Claude Code run | Left next to the Rust | Mistakes noticed | Time, list price |
| --- | --- | --- | --- |
| Sonnet 5.6 alone | nothing | 0 of 20 | 14&nbsp;min, $1.10 |
| Sonnet 5.6 with the skill | 2,120 recorded runs, 5 tests | 17 of 20 | 19&nbsp;min, $1.99 |
| Opus 5.6 alone | 4 tests | 4 of 20 | 16&nbsp;min, $2.30 |
| Opus 5.6 with the skill | 838 recorded runs, 16 tests | 17 of 20 | 8&nbsp;min, $2.26 |

Without the skill, Claude also compared the two programs on more than 30,000 random commands, and then left that script out of the project. The next change would have started from zero.

So what does the next session do? We asked 24 fresh Claude sessions for a small cleanup of a finished port. With a four line note in the project, all 16 ran the recorded checks after their last edit. Without one, 3 of 8 did. The skill now leaves that note in `rust/DECISIONS.md`.

Each row is one run from 30 December 2026, so read time and price as rough. Two earlier runs with the skill skipped our checks, because the skill waited for a person to answer. We changed the skill that day, and the table shows the runs after the change.

## What Claude does with it

1. **Measure.** `worth-it` and `profile` run your program and find the function that takes the time. When Rust can't help, the answer is to keep the original.
2. **Record.** The original runs with real and made-up inputs, and every answer, error and printed line is saved.
3. **Port.** Claude writes the Rust for one piece and leaves the rest of your code alone.
4. **Compare.** `diff` replays the recording on the Rust version and names each input that differs.
5. **Gate.** `gate` tries new inputs where it can, and refuses copied answers, unexplained `unsafe` code and lost tests.
6. **Switch.** Your callers get the Rust version. `RUST_ANYTHING_MODE=old` brings the original back.

## Good things to ask for

| You want | Ask Claude Code |
| --- | --- |
| To know if Rust helps at all | `Is Rust worth it for this project? Measure it first.` |
| One slow function faster | `Find the slowest function in bench.py and port it to Rust.` |
| A server moved step by step | `Move this Express server to Rust, one route at a time.` |
| A finished port checked | `Does the Rust CLI in rust/ still print what the Python one prints?` |

## Which skill for which job

There are several skills for Rust, and they do different things. We read their pages on 30 December 2026 and did not run them.

| Skill | Best for | How it checks a port |
| --- | --- | --- |
| Rust Anything | Existing code that must behave the same afterwards. Functions, command line tools, HTTP servers | Records the original, replays it, then tries new inputs |
| [BeautifulRust](https://github.com/morganlinton/BeautifulRust) | Well-written Rust, also for new code. Ports from C, C++, Python, Go and JavaScript | Ports your tests first, then `cargo test` and clippy |
| [rewrite-it-in-rust](https://github.com/luckberonne/rewrite-it-in-rust) | A yes or no before you start, and a plan in waves | Runs both programs and compares exit code and output |
| [code-modernization](https://github.com/anthropics/claude-plugins-official/tree/main/plugins/code-modernization), by Anthropic | Big old systems with rules nobody wrote down, in many languages | Runs both on the same inputs, one verdict per module. Its README has no finished Rust run yet |
| [rewrite-rs/skills](https://github.com/rewrite-rs/skills) | Advice for one source language, such as Java or C++ | Tells the agent how to prove the port, without a tool for it |

They can work together. BeautifulRust helps Claude write the Rust, Rust Anything tells you if it is right.

## What it can't do

- **It proves nothing about inputs nobody tried.** A pass means the same answers on the recorded and the new inputs. [What it can't catch](/docs/concepts/limits) has the list.
- **It runs your code for real.** Work on a copy, with a test database.
- **It can end in a no.** Of 32 ports that Claude made for us, 21 were right and faster, 5 were right but slower, and 6 did not pass. [All the numbers](/blog/is-a-rust-rewrite-worth-it).
- **It doesn't decide for you.** When Rust should answer differently on purpose, Claude has to ask you. The plugin's tools refuse to accept a difference, and the skill tells Claude not to go around them.

## Questions

### Is there a Claude Code skill for porting code to Rust?

Yes. Rust Anything is a plugin with a skill and an MCP server for Claude Code. Install the program with `npm install -g rust-anything`, then the plugin with `claude plugin install rust-anything --marketplace erkamyaman/rust-anything`.

### Which languages can it port?

TypeScript, JavaScript, Python, Go, Ruby, Java, C, PHP, C#, Kotlin, PowerShell and Swift. A command line program or an HTTP server in another language can be compared as a whole. The [language pages](/docs/languages/overview) say what was tested in each one.

### What does a port cost in tokens?

Our 32 small ports took 50 million tokens, $6.96 at list price. One port cost between 2 and 64 cents.

### Can Claude Code port a whole project?

Yes, piece by piece. A small Rust program stands in front of the original, serves the routes or commands that are done and passes on the rest. The [guide for whole apps](/docs/whole-apps/overview) has the steps.

### Does it work with Codex and Cursor?

Yes. `rust-anything setup` adds the same skill and tools to Codex, Cursor, Gemini CLI, OpenCode and AtomCode. See [Set up your agent](/docs/introduction/agents). Codex has [its own page](/docs/agents/codex).

### Do I need the plugin?

No. `rust-anything setup` gives Claude Code the same skill and tools without a plugin. Take one of the two ways, not both. The program also works without any agent.
