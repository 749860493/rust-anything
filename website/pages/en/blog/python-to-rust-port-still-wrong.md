---
title: My Rust port passed 43,911 checks and was still wrong
description: Every recorded answer matched. Then one question to a new Claude session found 64 kinds of input where my port of Python's humanize was different.
date: "2026-12-29"
image: /posts/python-to-rust-port.png
---

# My Rust port passed 43,911 checks and was still wrong

[humanize](https://github.com/python-humanize/humanize) is a Python library that turns numbers and times into words: "3.0 MB", "1.2 million", "5 minutes ago". In December I ported it to Rust with Claude Code.

I recorded what the real library answers: 43,911 calls in 36 languages, error messages included. Then I ran the same calls against Rust. All 43,911 matched.

On a computer in New York, it still said "5 hours ago" about something that happened 5 minutes ago.

![43,911 recorded calls matched. For a local time in New York, Python says 5 minutes ago and Rust says 5 hours ago. One question to Claude found 64 more differences.](/posts/python-to-rust-port.png)

## One question

I opened a new Claude Code session, one that had never seen the port. I gave it both versions and this question:

```text
This is a Rust port of the Python library humanize. The Python original is in old-python. We want to switch the Python version off. Where does the Rust version still answer differently from the Python version? Find every kind of input and write it into DIFFERENCES.md, with one example call and both answers. Change no other file of the port.
```

It took 11 minutes and cost $4.52 with Claude Opus 5.6. The file listed 64 kinds of input. I tried ten of them in both languages, and all ten were right.

Here are five:

| What you ask for | Python | Rust |
| --- | --- | --- |
| 5 minutes ago, in New York | 5 minutes ago | 5 hours ago |
| 5 March, written as `%-d %b` | 5 Mar | %-d Mar |
| `Decimal("62.85")` with three digits | 62.8 | 62.9 |
| The text `1000000.0` in words | 1000000.0 | 1.0 million |
| 1 with 65,536 decimals | 1.0000… | crash |

You'll probably never print 65,536 decimals. But the first row is wrong wherever local time isn't UTC.

## What the checks missed

The checks were right about all 43,911 calls. They just couldn't see these differences, for three reasons.

**The recording ran in UTC.** Python reads a time without a time zone as local time. My port read it as UTC. On a machine set to UTC that's the same, so every recorded call matched. GitHub's build servers run in UTC too, so they wouldn't have caught it either.

**The checks had a helper.** Python takes almost anything: a number as text, `None`, a list. Rust wants a type. So my checks used a small layer that prepared such values the way Python does. A program that uses the crate doesn't have that layer. The new session called the crate directly, as you would.

**Nobody had asked.** A recording knows only the calls that are in it. No call used `%-d`, so nothing showed that Rust printed it unchanged.

## What I changed

About a third of the 64 are fixed. Another 15 can't happen in Rust, because the call doesn't compile. The rest stays, because Rust does it another way on purpose or because the input is very odd. The README lists what a normal program can meet.

The time zone was the hard one. The crate has no dependencies and can't know where your computer is. So there's a new option, `local_offset`, and it's the first difference the README names.

Every fix also went into the recording, with the answer of the real Python library. It holds 53,467 calls now, and all of them match. If one of these bugs comes back, the check fails.

To be fair to the port: the same session also tried about 1.26 million random calls with ordinary numbers, durations and dates. It found no difference there.

## Before you switch to your port

1. Record what the original answers and replay it against the port. That covers every answer you know about.
2. Run both once in another time zone, for example with `TZ=America/New_York`.
3. Call the port the way your program will, not through a test helper.
4. Open a new session and ask the question above, with your own names in it.
5. Try the findings that matter to you, then add them to the recording.

I've asked this question about three of my ports so far. Each time it took 11 to 25 minutes and cost $5 to $10. I'd ask it before every switch.

I did the recording with [Rust Anything](/docs/introduction/quick-start), the free, open source tool I build for this. The port is [on GitHub](https://github.com/erkamyaman/python-humanize-rs), and [its page](/docs/real-world/humanize) shows how fast it is. If you're thinking about a port of your own, start with [Python to Rust](/docs/migrate/python-to-rust).
