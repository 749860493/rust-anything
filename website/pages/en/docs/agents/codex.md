---
title: Codex skill for porting code to Rust
description: A free Codex plugin that ports code to Rust and checks it against the original. Three lines to install, and how to run it when nobody is there to answer.
---

# Codex skill for porting code to Rust

**Rust Anything is a free Codex plugin that ports your code to Rust and checks the result against the original.** Codex writes the Rust. The tool records what your old program really answers, replays the same calls on the new one and shows every difference. It is open source under the MIT license and needs no account.

## Install

```sh
npm install -g rust-anything     # or: cargo install rust-anything
codex plugin marketplace add erkamyaman/rust-anything --sparse .agents --sparse plugin
codex plugin add rust-anything@rust-anything
```

The first line is the program that records and compares. The other two add the plugin, with the skill and the tools for Codex. Keep the `--sparse` parts: they load the plugin alone instead of the whole repository. Start a new session in your project and ask:

```text
Use rust-anything to port src/search.ts to Rust. Show me the plan first.
```

**In your editor**, run `rust-anything setup` instead of the two plugin lines, because the Codex extension has no plugins. It writes the same tools and the same skill to `~/.codex`, which the extension shares with the Codex CLI and the ChatGPT desktop app. Use one of the two ways, not both.

## Say its name

Since version 0.176, Codex shows its model only the names of your skills, not what they are for. So a plain "port this to Rust" can miss it. Name the skill in your request, or type `$` and pick it from the list.

To name it once for everybody in the project, put this line into `AGENTS.md`:

```text
To port, rewrite or migrate code to Rust, use the rust-anything skill.
```

## What Codex asks you

Codex asks you before one of our tools runs code. For a build, the question is `Allow the rust-anything MCP server to run tool "build"?`. You can allow it once, for this session or always. Tools that only read run without a question.

Codex runs shell commands in a sandbox without network. A plain `cargo build` can't download packages there, so Codex has to ask you first. The plugin's tools run outside that sandbox and build right away. That also means they run your code outside of it: work on a copy, with a test database.

## Run it without you

`codex exec` has nobody to ask, so it refuses every tool that runs code. Without them there is no recording and no gate. Allow them first, in `~/.codex/config.toml`:

::: tabs
== Plugin
```toml
[plugins."rust-anything@rust-anything".mcp_servers.rust-anything]
default_tools_approval_mode = "approve"
```
== rust-anything setup
```toml
[mcp_servers.rust-anything]
default_tools_approval_mode = "approve"
```
:::

This also allows the tools that change your own files, so start on a new branch:

```sh
git switch -c rust-port
codex exec --sandbox workspace-write \
  "Use rust-anything to port src/search.ts to Rust. Nobody can answer questions."
```

The skill has rules for this case. It takes the answer it recommends, writes each one into `rust/DECISIONS.md` and doesn't loosen any check.

## Give long steps time

Codex stops a tool that takes too long: after 60 seconds by its docs, after 300 in the version we tried. A first build or a big gate can need more, so the plugin asks for an hour. If you used `rust-anything setup`, add this line under `[mcp_servers.rust-anything]` (versions after 6.5.0 write it for you):

```toml
tool_timeout_sec = 3600
```

## Good things to ask for

| You want | Ask Codex |
| --- | --- |
| To know if Rust helps at all | `Use rust-anything: is Rust worth it for this project? Measure it first.` |
| One slow function faster | `Use rust-anything to find the slowest function in bench.py and port it to Rust.` |
| A server moved step by step | `Use rust-anything to move this Express server to Rust, one route at a time.` |
| A finished port checked | `Use rust-anything: does the Rust CLI in rust/ still print what the Python one prints?` |

## Does it help? {#does-it-help}

We measured the skill in Claude Code, not in Codex. There, the ports made with the skill noticed 17 of 20 mistakes that we planted later, and the ports made without it 0 and 4. [The whole test, and how other skills check a port](/docs/agents/claude-code#does-it-help).

In Codex itself we tried the setup on 31 December 2026, with version 0.180: both ways to install, the questions, the refusals, the time limit, and a build, a comparison and a gate. A small script played the model, so we can't say yet how well Codex ports.

## What it can't do

- **It proves nothing about inputs nobody tried.** A pass means the same answers on the recorded and the new inputs. [What it can't catch](/docs/concepts/limits) has the list.
- **It can end in a no.** Of 32 small ports that an agent made for us, 21 were right and faster, 5 were right but slower, and 6 did not pass. [All the numbers](/blog/is-a-rust-rewrite-worth-it).
- **It doesn't decide for you.** When Rust should answer differently on purpose, Codex has to ask you.

## Questions

### Is there a Codex skill for porting code to Rust?

Yes. Rust Anything is a plugin with a skill and an MCP server for Codex. It is free and open source. The three lines to install it are at the top of this page.

### Why does Codex not use the skill?

It probably never saw what the skill does, only its name. Write "use rust-anything" in your request. If Codex doesn't know the name, start a new session: it reads new skills only at the start.

### What does "MCP tool call cancelled: interactive approval is unavailable in exec mode" mean?

`codex exec` can't ask you, so Codex refuses tools that run code. Set `default_tools_approval_mode = "approve"` as shown in [Run it without you](#run-it-without-you).

### Does it work in the ChatGPT desktop app?

Yes, Codex in the desktop app uses the same plugins and the same settings as the CLI. If it can't find the `rust-anything` program, use `rust-anything setup`: it writes down the full path.

### Which languages can it port?

TypeScript, JavaScript, Python, Go, Ruby, Java, C, PHP, C#, Kotlin, PowerShell and Swift. A command line program or an HTTP server in another language can be compared as a whole. The [language pages](/docs/languages/overview) say what was tested in each one.

### Can I use Codex and Claude Code on the same port?

Yes. The recording, the decisions and the map of the port are files in your project, so one agent can go on where the other stopped. [The page for Claude Code](/docs/agents/claude-code) has the install lines.
