---
title: "What breaks when you port code to Rust: 40 differences"
description: The same line gives another answer in Rust than in Python, JavaScript, Ruby, PHP, Go, Java or C#. 40 cases we ran in all of them, with the fix for each group.
---

# What breaks when you port code to Rust

**The port compiles, the tests are green, and the answer is still different.** These 40 lines are the usual reasons. We ran them on 29 December 2026 in Rust 1.100 (with `serde_json` 1 and `regex` 1), Python 3.13, Node.js 24, Ruby 4.0, PHP 8.5, Go 1.24, Java 21 and .NET 11.

## Rounding and division

| What you run | Rust | Other languages |
| --- | --- | --- |
| Round `2.5` | `3` | `2` in Python and C# |
| Round `-2.5` | `-3` | `-2` in Python, JavaScript, Java and C# |
| `0.125` with two decimals | `0.12` | `0.13` in JavaScript, Java and PHP's `number_format` |
| `2.5` without decimals | `2` | `3` in JavaScript, Java and PHP's `number_format` |
| `-7` divided by `2`, whole numbers | `-3` | `-4` in Python and Ruby |
| `-7` modulo `3` | `-1` | `2` in Python and Ruby |

Rust rounds in two ways. `round()` goes away from zero and `format!("{:.0}")` goes to the even number, so `2.5` becomes `3` or `2`. For Python's and C#'s `round`, use `round_ties_even()`. For Python's and Ruby's division, use `div_euclid` and `rem_euclid` when the divisor is positive.

`1.005` with two decimals is `1.00` in Rust and `1.01` with Java's `String.format`, `round` in PHP and Ruby, C#'s `"0.00"` and `Intl.NumberFormat` in JavaScript. [Rounding to 2 decimals](/blog/rounding-to-2-decimals) has the reason and a Rust function that does it their way.

## Numbers as text

| What you run | Rust | Other languages |
| --- | --- | --- |
| `1e21` | `1000000000000000000000` | `1e+21` in Python, JavaScript and Go, `1.0E21` in Java |
| `0.0000001` | `0.0000001` | `1e-7` in JavaScript, `1e-07` in Python and Go |
| `1.0` | `1` | `1.0` in Python, Ruby and Java |
| `-0.0` | `-0` | `0` in JavaScript, `-0.0` in Python, Ruby and Java |

`format!("{:?}")` gives `1.0`, `1e21` and `1e-7`. That is closer to Python and JavaScript, and still not the same.

## Very large numbers

| What you run | Rust | Other languages |
| --- | --- | --- |
| The largest 64-bit number plus 1 | Stops in a debug build, `-9223372036854775808` in a release build | Exact in Python and Ruby, `9223372036854776000` in JavaScript |
| `1e20` as a whole number | `9223372036854775807` | Exact in Python, Ruby and JavaScript |

`cargo test` runs the debug build and your users get the release build, so in the first row Rust disagrees with itself. `checked_add` notices it in both.

## Text

| What you run | Rust | Other languages |
| --- | --- | --- |
| Length of `"😀"` | `4` | `1` in Python and Ruby, `2` in JavaScript, Java and C# |
| Length of `"é"` | `2` | `1` in Python, Ruby, JavaScript, Java and C# |
| The first 3 of `"naïve"` | Stops, because byte 3 is inside `ï` | `naï` in Python, Ruby, JavaScript, Java and C# |
| 1 to 100 of `"hello"` | Stops | `ello` in Python, Ruby, JavaScript and PHP |
| `"ß"` in upper case | `SS` | `ß` in Go, C# and PHP's `strtoupper` |
| `trim` with a no-break space | Removed | Kept in Ruby, PHP and Java |
| `trim` with a byte order mark | Kept | Removed in JavaScript |
| Replace `-` in `"a-b-c"` | All of them | Only the first in JavaScript's `replace` |
| Split `"abc"` at `""` | 5 parts, the first and the last are empty | 3 parts in JavaScript, Ruby, Go and Java |

`len()` counts bytes. `chars().count()` counts like Python and Ruby, and `encode_utf16().count()` like JavaScript, Java and C#. `s.get(0..3)` gives `None` where `s[0..3]` stops the program.

## Sorting

| What you run | Rust | Other languages |
| --- | --- | --- |
| `10, 9, 1` | `1, 9, 10` | `1, 10, 9` in JavaScript |
| `b, a, B, A` | `A, B, a, b` | `a, A, b, B` in C# |

## Numbers from text

| What you run | Rust | Other languages |
| --- | --- | --- |
| `"12abc"` | Error | `12` in Ruby, PHP and JavaScript's `parseInt` |
| `" 42 "` | Error | `42` in Python, JavaScript, Ruby, PHP and C# |
| `""` | Error | `0` in Ruby, PHP and JavaScript's `Number` |
| `"1_000"` | Error | `1000` in Python and Ruby |

## Regular expressions

| What you run | Rust | Other languages |
| --- | --- | --- |
| `^\d+$` on `"12\n"` | No match | Match in Python, Ruby, PHP, Java and C# |
| `^\d$` on `"٣"`, an Arabic 3 | Match | No match in JavaScript, Ruby, PHP, Go and Java |
| `^\w$` on `"é"` | Match | No match in JavaScript, Ruby, PHP, Go and Java |

Write `[0-9]` for plain digits, and `\n?$` where the old program accepted a line end.

## JSON

| What you run | Rust | Other languages |
| --- | --- | --- |
| `"é"` | `"é"` | `"\u00e9"` in Python and PHP, `"\u00E9"` in C# |
| `"😀"` | `"😀"` | `"\ud83d\ude00"` in Python and PHP, `"\uD83D\uDE00"` in C# |
| `"<"` | `"<"` | `"\u003c"` in Go, `"\u003C"` in C# |
| `"/"` | `"/"` | `"\/"` in PHP |
| `1.0` | `1.0` | `1` in JavaScript, PHP, Go and C# |
| `NaN` | `null` | `NaN` in Python, an error in Ruby, Go and C# |
| An object | `{"a":1}` | `{"a": 1}` with a space in Python |
| `{"b":1,"a":2}`, read and written again | `{"a":2,"b":1}` | Same order as before in Python, JavaScript, Ruby, PHP and C# |

`serde_json` keeps the order with its `preserve_order` feature.

## Dividing by zero

| What you run | Rust | Other languages |
| --- | --- | --- |
| `0.0 / 0.0` | `NaN` | Error in Python and PHP |
| `1.0 / 0.0` as text | `inf` | `Infinity` in JavaScript, Ruby and Java, an error in Python and PHP |

## Why the tests stay green

A test holds the inputs someone thought of, often `3`, `7` and `"hello"`. The lines above need a half, a minus sign, an accent, an emoji, an empty text or a line end.

Anthropic's Rust version of its Messages API [passed about 98% of its tests](https://www.anthropic.com/research/migrating-api-to-rust) while only about a quarter of the inputs matched on live traffic. One of the causes was the way Python writes an emoji in JSON. Anthropic did not use Rust Anything for it.

## Find the ones in your code

For a first look, paste a function into the [port checker](/docs/migrate/port-checker). It marks the lines in this list.

Then ask the old program instead of guessing. This runs your Python on generated inputs and on every call your tests make, saves the answers, and compares the Rust version with them:

```sh
rust-anything bridge . text.py
rust-anything record rust/text-rs --from-tests -- pytest
rust-anything build rust/text-rs
rust-anything diff rust/text-rs
```

[`diff`](/docs/concepts/diff) shows the inputs that give another answer, and names the likely cause when it sees one, for example rounding, whitespace or a number that became text. For a whole program, [record it from the outside](/docs/migrate/incremental-rewrite).

## Questions

### Does Rust round differently than Python?

Yes. Python's `round(2.5)` is `2` and Rust's `2.5_f64.round()` is `3`. When a number is exactly in the middle, Python goes to the even neighbor and Rust goes away from zero. `round_ties_even()` does it Python's way.

### Why does my string slice panic in Rust?

A slice counts bytes, and a character like `ï` takes two. Cutting inside a character or after the end of the text stops the program. `s.get(0..3)` gives `None` instead, and `s.chars()` goes through the text character by character.

### Will `cargo test` find these differences?

Only if a test has such an input and the expected answer came from the old program. An answer written by whoever wrote the port often has the same mistake in it.

## Where Pro helps

Everything on this page is free. With [Rust Anything Pro](/pro#lookup) your agent can also look up which Rust crate replaces a library you use, and what that crate does differently.

Next: [From Python](/docs/migrate/python-to-rust) · [From TypeScript](/docs/migrate/typescript-to-rust) · [From Go](/docs/migrate/go-to-rust) · [From Java](/docs/migrate/java-to-rust) · [Programs rewritten in Rust](/docs/migrate/rewritten-in-rust)
