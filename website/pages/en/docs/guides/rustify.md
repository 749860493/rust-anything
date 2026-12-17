---
title: Rustify
description: "Try one Rust port in a copy of your Git project with the Rust Anything desktop app for Apple Silicon."
---

# Rustify

[![Rustify for Apple Silicon](/brand/rustify-mac.svg)](https://github.com/erkamyaman/rustify/releases/tag/v0.1.0)

Rustify is the desktop app for Rust Anything. Choose a Git folder and run a command you already use. Rust Anything profiles the command, picks one function and records its behavior. You decide whether to prepare a task or let your coding tool write the Rust.

## Source languages

Rustify uses the command you enter to identify the source language. Install the matching runtime before running your project.

| Source languages | After verification |
| --- | --- |
| Python, JavaScript, TypeScript | Rust Anything can enable the port in the copy if it passes the checks and runs at least as fast as the original. |
| Go, Java, Ruby | The run stops after verification. Follow the report to try the shadow module. |

## Desktop platforms

Rustify is available for **macOS on Apple Silicon**. Windows and Linux versions are planned. The Rust Anything CLI is available separately.

## Install on Mac

[Download Rustify for Apple Silicon](https://github.com/erkamyaman/rustify/releases/tag/v0.1.0). Compare the zip with SHA256SUMS, unzip it and move Rustify.app into Applications. This build is ad hoc signed and has no Apple notarization. If macOS blocks it, build from the repository with Cargo.

The app includes Rust Anything 6.1.0. Install Git, Rust with Cargo, Clippy and rustfmt, and the runtime for your project. Start with Python 3 for the example below.

## Try a project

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

## Read the result

**Verified and enabled in the copy** means the port passed the recorded cases and the checks for that run. Review the changes before bringing them into your project. A match only covers the inputs tested.

**Replay mismatch** means at least one result differed. Check the failing input before changing the implementation. If every call matched but the port was slower, Rust Anything leaves the port off. Try a larger unit of work to reduce the cost of crossing the language boundary.

Use **Copy report** to save the result. On macOS, copies and logs live in `~/Library/Application Support/Rustify RA/ports`. Review logs for sensitive information before sharing. Remove old copies when finished.

## What can run

Only open trusted source projects. The workload and your chosen tool run with your permissions. They can read files outside the copy. Your agent may send code to a provider and incur charges. Task only still executes the workload.

The copy excludes uncommitted changes, untracked dependencies and initialized submodules. If a command fails, first check that it works in a fresh clone. Use a direct command with arguments. Shell pipes and redirection are unavailable.
