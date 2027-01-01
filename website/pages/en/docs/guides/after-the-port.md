---
title: "After a rewrite in Rust: how your team keeps it right"
description: "What to keep after moving a program to Rust, how to check every later change, and what to write down for a team that is new to Rust."
---

# After the port

The Rust version answers now. From here on other people will change it, and some of them never saw the old program. These steps keep it right. All but the last one are free.

## Keep the recording

Commit `cases.jsonl` with the Rust code. It holds the inputs and what the old program answered, so it still knows how the program should behave when the old code is gone. Keep data of real people out of it.

## Check every change

Run the [gate](/docs/concepts/gate) on each pull request. In GitHub Actions:

```yaml
- uses: actions/checkout@v4
- uses: erkamyaman/rust-anything@main
  with:
    crates: rust/parse-rs
    base: ${{ github.event.pull_request.base.sha }}
```

The check turns red when a recorded answer changes. With `base`, it also turns red when somebody deletes a test or records fewer cases. The runner needs Rust and whatever the old program runs on.

Did you move a whole command line tool? [`rust-anything app lift`](/docs/whole-apps/lift) turns the recorded cases into a Rust test, and `cargo test` runs it without the old program. It leaves out a few kinds of cases. `rust-anything app replay` still checks those.

## Change an answer on purpose

Sometimes the old answer was wrong, or the rule is a new one. Add a line with the reason to [`known-diffs.jsonl`](/docs/concepts/diff#known-diffs). The gate stays red until somebody accepts the new line, so no difference slips in unseen.

## Watch the old program while it still changes

As long as both versions exist, the old one gets fixes too. `rust-anything drift <crate>` asks it the recorded inputs again and lists the answers that are different now. `rust-anything app drift .` does the same for a whole CLI or server. Run it every week until the old code is deleted.

## Write down what the code can't tell

Somebody who is new to the project needs to know:

- What moved where
- Which answers differ from the old program, and why
- What looks wrong and is meant that way
- How to change a rule
- How to go back

Write it while the old program still runs. Later you can't ask it anymore.

## Let your coding agent write it

With the [company pack](/companies), your coding agent writes these pages during the port. Every sentence about behavior has a real answer of the old program behind it. The agent also writes a skill that says what must not break, and a check turns red when a page is out of date. This is [a real page](/companies#page) from our port of Fuse.js.

It costs $499 once for one company, two programs and any number of people. We tested it on our own ports from Python and JavaScript, not on other languages or other companies' programs.

Next: [Rollout](/docs/guides/rollout) · [Gate](/docs/concepts/gate) · [Lift](/docs/whole-apps/lift)
