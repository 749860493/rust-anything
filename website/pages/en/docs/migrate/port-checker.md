<script>
import PortChecker from "../../../../components/docs/PortChecker" with { island: "load" }
import ProCard from "../../../../components/docs/ProCard" with { island: "load" }
</script>

---
title: "Converting code to Rust? See which lines answer differently"
description: "Before you convert Python, JavaScript, Java, C#, Go, PHP or Ruby to Rust: paste the function and see which lines give another answer, with an input for each."
---

# Rust port checker

**Paste a function and see which lines give another answer in Rust, with an input that shows it.** The check runs in your browser. Your code isn't sent anywhere.

<ProCard />

<PortChecker />

## What it looks for

| Language | It marks |
| --- | --- |
| JavaScript, TypeScript | `toFixed`, `Math.round`, `Intl.NumberFormat`, `length`, `slice`, `sort()`, `parseInt`, `Number`, `replace`, `split("")`, `trim`, `JSON`, `String`, `\d` and `\w` |
| Python | `round`, `//`, `%`, `/`, `**`, `len`, slices, `str` and f-strings, `int`, `float`, `json`, `$` in a regex |
| Java | `Math.round`, `%.2f`, `length`, `substring`, `trim`, `split("")`, `valueOf`, `\\d` and `$` in a regex |
| C# | `Math.Round`, `ToString("0.00")`, `Length`, `Substring`, `ToUpper`, sorting, `Parse`, `JsonSerializer`, `$` in a regex |
| Go | `ToUpper`, `FormatFloat` and `Sprint`, `json.Marshal`, `Split(s, "")`, `\d` in a regex |
| PHP | `round`, `number_format`, `(int)`, `substr`, `trim`, `strtoupper`, `json_encode`, `json_decode`, `\d` and `$` in a regex |
| Ruby | `round(2)`, `/`, `%`, `length`, `[0, 3]`, `to_i`, `to_s` and `#{}`, `strip`, `split("")`, `JSON.parse`, `\d` and `$` in a regex |

We ran each pair of answers on 31 December 2026: Rust 1.100, Node.js 24, Python 3.13, Java 21, .NET 11, Go 1.24, PHP 8.5 and Ruby 4.0. The longer list, with the fix for each group, is in [What breaks](/docs/migrate/what-breaks).

## What it can't see

It reads your code as text and knows no types. `len(x)` is fine for a list and different for a word with an accent, so read each mark as a question.

It also only knows the usual reasons. One of our own ports matched 43,911 calls and [still said "5 hours ago" in New York](/blog/python-to-rust-port-still-wrong) for something from 5 minutes ago. No list would have found that.

## Let the old program answer

To be sure, save what the original really answers and compare the Rust version with it. This does it for a Python file, with generated inputs and every call your tests make:

```sh
rust-anything bridge . text.py
rust-anything record rust/text-rs --from-tests -- pytest
rust-anything build rust/text-rs
rust-anything diff rust/text-rs
```

[Quick start](/docs/introduction/quick-start) shows it step by step, and your agent can do all of it with the [Claude Code plugin](/docs/agents/claude-code) or in [Codex](/docs/agents/codex).

## Questions

### Is this a Python to Rust converter?

No. A converter or your AI agent writes the Rust. This shows the lines where the obvious Rust gives another answer, so you know what to check in what they wrote. It works the same way for the other six languages.

### Is my code sent to a server?

No. The list is part of the page and the check runs in your browser. We only count that the checker was used, never what you pasted.

### Why does it mark a line that is fine?

Because it can't tell a word from a list, or a price from a page number. A marked line isn't wrong. It is a line where the obvious Rust can give another answer for some input.

### Can my AI agent use the result?

Yes. "Copy this list for your agent" copies the marked lines with both answers. Paste it next to your request, and the agent knows what to keep.
