---
title: Rustify
description: "Port a function, CLI or HTTP server to Rust and replay recorded cases on Apple Silicon."
---

# Rustify

[![Rustify for Apple Silicon](/brand/rustify-mac.svg)](https://github.com/erkamyaman/rustify/releases/tag/v0.2.0)

Rustify brings Rust Anything to the Mac desktop. Choose a Git project and a command. You can prepare a task for review or let your coding tool write Rust in a copy of the project.

## Whole app migration

[Rustify 0.2.0](https://github.com/erkamyaman/rustify/releases/tag/v0.2.0) includes whole CLI and HTTP server migration alongside Function mode.

![Rustify migrating a Python CLI and matching 12 recorded cases](/brand/rustify-cli.gif)

The demo uses a deterministic local adapter. Playback timing is edited.

1. Choose **Whole CLI app** or **HTTP server** and a trusted Git project. Rustify clones the latest commit. Make sure the command works in a fresh clone without an install step.
2. Enter the entry point, such as `python3 main.py` or `python3 server.py`. The HTTP server must listen on the port specified by the `PORT` environment variable.
3. Optionally enter a committed path like `cases.jsonl` relative to the project root. Add examples of normal operations and failures. Without examples, coverage may be as narrow as one invocation.
4. Choose a coding tool, approve the command and click **Migrate app and replay**. **Task only** stops after recording and writing the plan and task.
5. Click **Open run folder**. Inspect `work/rust-port`, the numbered replay folders and the report before integrating anything.

For a CLI, put one object per line in the cases file.

```jsonl
{"name":"two-words","args":["hello","world"]}
{"name":"empty","args":[],"stdin":""}
```

For a server, use request cases.

```jsonl
{"name":"health","method":"GET","path":"/health"}
{"name":"missing","method":"GET","path":"/missing"}
```

Rustify checks the recording against the original before handing the application to your tool in a separate checkout. The tool reads a prompt on stdin and creates a Cargo binary named `rustify-app` under `rust-port`. Rustify builds it in release mode and replays the recorded cases in a fresh folder containing the binary and cases. It can send build errors or replay differences back for up to two repairs. Check `record.json`, `baseline.json`, `run.log` and each replay's `result.json` for details.

A match covers the recorded cases for one entry point. Review the code for missing features, runtime dependencies and side effects. Test your database, external services, static assets and other entry points separately. GUI automation and automatic replacement of the original application are outside this workflow.

Use disposable data. Clones are not security sandboxes. The original command runs repeatedly, and generated code, dependencies and build scripts run with your permissions. Your coding tool may send source, command arguments and replay differences to its provider. Keep credentials and production data out of the run.

## Assess a project

![Rustify measuring a Python project, scoring it with Pro, then assessing it as a whole CLI app](/brand/rustify-assess.gif)

The frames are rendered from Rustify's own views with sample data. Assess ships in Rustify 0.3.0. Until that release is out, [build Rustify from source](https://github.com/erkamyaman/rustify#build-and-test).

1. Open **Assess** (⌘5) and choose a trusted project folder.
2. Enter the command that runs a realistic workload, such as `python3 bench.py`, and a target speedup, such as 1.3.
3. Pick **Hot functions**, **Whole CLI app** or **HTTP server**, then click **Measure**. Rustify runs the workload once with `rust-anything profile`. It lists each portable function's share of the run and its ceiling. For a whole app it also counts the source files and lines, times the runtime's own startup and measures peak memory.
4. With a [Pro](/pro#worth-it) key, click **Score with Pro** for the verdict, a realistic speedup range and the token cost of each plan. **Show what is sent** prints the request first: refs, numbers and public package names only.
5. Click **Copy report** to keep the result with real function names.

Without Pro, run `rust-anything worth-it . -- <workload>` in a terminal for the [free answer](/docs/concepts/worth-it).

### Rustify and Pro

- **Free:** measuring, the ceilings, porting, recording and replay all run locally without a key.
- **With a key:** paste it into **Pro key** on the Assess page and click **Save key**. Rustify keeps it in your settings folder (`~/Library/Application Support/rustify/pro-key` on a Mac), readable only by you. **Forget key** deletes it.
- **What leaves your computer:** only when you click **Score with Pro**, Rustify sends the key and a request with refs (u1, d1...), numbers and public package names to `mcp.rustanything.ai`. **Show what is sent** prints it first.
- **Coding tools:** if you added the Pro server to Claude Code or Codex for your user ([Pro setup](/pro/setup)), the tool Rustify starts for a port can use it too.

## Source languages

In Function mode, Rustify uses the command you enter to identify the source language. Install the matching runtime before running your project.

| Source languages | After verification |
| --- | --- |
| Python, JavaScript, TypeScript | Rust Anything can enable the port in the copy if it passes the checks and runs at least as fast as the original. |
| Go, Java, Ruby | The run stops after verification. Follow the report to try the shadow module. |

## Desktop platforms

Rustify is available for **macOS on Apple Silicon**. Windows and Linux versions are planned. The Rust Anything CLI is available separately.

## Install on Mac

[Download Rustify 0.2.0 for Apple Silicon](https://github.com/erkamyaman/rustify/releases/download/v0.2.0/Rustify-0.2.0-macOS-arm64.zip). Compare the zip with [SHA256SUMS](https://github.com/erkamyaman/rustify/releases/download/v0.2.0/SHA256SUMS), unzip it and move Rustify.app into Applications. This build is ad hoc signed and has no Apple notarization. If macOS blocks it, build from the repository with Cargo.

The app includes Rust Anything 6.1.0. Install Git, Rust with Cargo, Clippy and rustfmt, and the runtime for your project. Start with Python 3 for the example below.

## Try a function

From the Rustify source folder, create a tiny standalone Git project.

```sh
cp -R demo rustify-example
cd rustify-example
git init
git add main.py calc.py
git commit -m "Add score workload"
```

1. Drop the rustify-example folder into Rustify. Check that the workload reads `python3 main.py`. Leave the function blank for automatic selection.
2. Select **Task only**, review the command and confirm that you trust the project. Click **Prepare Rust task**. Read the generated TASK.md in the run folder.
3. To try a port, select a configured Claude Code, Codex or OpenCode CLI. You can also choose **Local adapter** and enter one executable name on PATH. It must accept the task on standard input and write src/port.rs. Keep secrets out of the workload and adapter name.
4. Confirm the tool and click **Port and verify**. Keep Rustify open during the run. Each run starts from the latest commit in a new copy.

## Choose a handoff

Select DeepSeek to prepare a task for manual sharing. No DeepSeek request is made. Use Task only for Gemini or Antigravity. Read the task and remove any private material before sharing it.

Open **Settings** to show or hide the workflow stages and live log for this session. The tool list checks for files on PATH. It does not verify sign-in or run commands.

## Read a function result

**Verified and enabled in the copy** means the port passed the recorded cases and the checks for that run. Review the changes before bringing them into your project. A match only covers the inputs tested.

**Replay mismatch** means at least one result differed. Check the failing input before changing the implementation. If every call matched but the port was slower, Rust Anything leaves the port off. Try a larger unit of work to reduce the cost of crossing the language boundary.

Use **Copy report** to save the result. On macOS, copies and logs live in `~/Library/Application Support/Rustify RA/ports`. Review logs for sensitive information before sharing. Remove old copies when finished.

## What can run

Only open trusted source projects. The workload and your chosen tool run with your permissions. They can read files outside the copy. Your agent may send code to a provider and incur charges. Task only still executes the workload.

The copy excludes uncommitted changes, untracked dependencies and initialized submodules. If a command fails, first check that it works in a fresh clone. Use a direct command with arguments. Shell pipes and redirection are unavailable.
