---
title: Rust migration tools compared
description: Where PyO3, napi-rs, trycmd, snapbox, Hurl, GoReplay and Rust Anything fit in a move to Rust, what each one does not do, and which to use together.
---

# Rust migration tools compared

A move to Rust has three separate jobs. Most tools do one of them well.

| Job | The question it answers | Tools |
| --- | --- | --- |
| **Connect** | How does my Python or Node code call Rust? | [PyO3](/docs/compare/pyo3), [napi-rs](/docs/compare/napi-rs) |
| **Test** | Does this program print or answer what I wrote down? | [trycmd and snapbox](/docs/compare/trycmd-snapbox), [Hurl](/docs/compare/hurl) |
| **Replay** | What happens when real traffic hits the new build? | [GoReplay](/docs/compare/goreplay) |

Rust Anything covers a fourth one: **does the Rust version still do what the original did?** It runs the original, saves its answers, and compares the port with them. It builds on the tools above where it can. Its Python bridges are PyO3 crates, its Node bridges are napi-rs crates, and its CLI cases are trycmd files.

## Which one do I need?

| Your situation | Start with |
| --- | --- |
| New Rust code that Python should call | PyO3 and maturin |
| New Rust code that Node should call | napi-rs |
| A Rust CLI with no older version to match | trycmd or snapbox |
| An HTTP API whose rules you can write down | Hurl |
| Production traffic you want to send to a test server | GoReplay |
| An existing program whose behavior must survive the rewrite | Rust Anything |
| You do not know if Rust is worth it yet | [`rust-anything worth-it`](/docs/concepts/worth-it), before any of them |

## What Rust Anything is not

- It does not write the Rust for you. You or your coding agent write it.
- It does not prove that two programs are equal. It compares them on the inputs you recorded and on new ones it generates. [What it can't catch](/docs/concepts/limits) lists the gaps.
- It does not route production traffic. Percentage rollouts belong to your load balancer.

## How these pages were written

Each page links to the other project's own documentation and was checked against it on 20 December 2026. If something is out of date or unfair, [open an issue](https://github.com/erkamyaman/rust-anything/issues).
