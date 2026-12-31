---
title: Port a program to Blood and check it against the original
description: Let a coding agent port your program to Blood, then run both on the same cases. Results from three ports and ten lines Blood answers differently.
---

# Port to Blood

**A coding agent can move your program to [Blood](https://blood-lang.org). Rust Anything shows you where the new program answers differently.** It runs the original, saves what it does and runs the Blood version on the same cases. It only starts programs, so the new one doesn't have to be written in Rust.

Blood is pre-alpha. Its makers say that it will change a lot, and that nothing stays compatible before version 1.0. Try it on a tool you can afford to fix again.

## What we measured

Claude Code ported three small programs for this page. We used Rust Anything 6.5.0 and Blood 0.0.28 on a Mac:

| Original | Same answers in Blood | Planted mistakes found |
| --- | --- | --- |
| Command line tool in Python, 132 lines | 315 of 315 cases | 8 of 8 |
| HTTP server in TypeScript, 126 lines | 251 of 251 | 6 of 8 |
| Command line tool in Rust, 158 lines | 354 of 354 | 7 of 8 |

For the last column we built 24 wrong versions with one mistake each. The three that got through were wrong in places no recorded case went to. After one more case for each, the check found them too.

**Passing every recorded case is not the end.** We tried the Python port on 1,200 files and command lines that nobody had recorded. With the 289 ordinary ones it was right every time. With the 911 odd ones it gave another answer in 384. After [step 4](#4.-try-inputs-nobody-recorded) it was right in all 1,200.

## 1. Record the original

You need [Rust Anything](/docs/introduction/install), Blood from [blood-lang.org](https://blood-lang.org) and a computer where the original runs.

```sh
npm install -g rust-anything
rust-anything app record . --fresh data -- python3 ledger.py
```

This takes the examples from your README, such as `$ python3 ledger.py summary data/march.csv`, runs them and tries variations with empty text, emoji and large numbers. `--fresh data` gives every case its own copy of that folder. The cases go into a folder called `rust`, also for a Blood port.

Then add your own cases, one per line, in a file called `inputs.jsonl`:

```json
{"name": "budget-enough", "args": ["summary", "data/march.csv", "--budget", "2000.5"]}
```

```sh
rust-anything app record . --fresh data --inputs inputs.jsonl -- python3 ledger.py
```

**Don't skip your own cases.** With the examples from the README alone, the check found 12 of the 24 planted mistakes. With 145 cases of our own it found 21.

For a server add `--http`. It has to take its port from the variable `PORT`:

```sh
rust-anything app record . --http --inputs inputs.jsonl -- node server.ts
```

## 2. Let your agent write the port

```text
Port ledger.py to Blood. Put the port into the folder blood/ with a package.blood.

Read first: blood guide, blood guide traps, blood guide std, blood guide testing.
Look up every std function before you use it: blood show --docs NAME (inside blood/).

The port must look the same from the outside: same output, same error text,
same exit codes, same files. These places differ between the languages:
- std.text.fmt_f64_fixed moves a half up, fmt_f64_fixed_ties_even goes to the even digit
- len() counts bytes, char_count() counts characters, JavaScript counts UTF-16 units
- trim() and split_whitespace() only know ASCII spaces
- std.text.lower and std.text.upper turn one character into one character
- 1.0, 1e16 and 0.00001 are printed differently in every language
- whole numbers stop the program when they get too large
- / cuts toward zero, % takes the sign of the left number

Repeat until every case passes:
1. blood check
2. blood build -o ../ledger-blood
3. rust-anything app replay . --build "./ledger-blood"
4. read rust/app-cases/replay-report.md and fix the cause in the Blood code

Never change rust/app-cases. Never write a recorded answer into the port.
If you see behavior that no case covers, add a case to inputs.jsonl and tell me.
```

We gave this prompt to two new Claude Code sessions, Opus 5.6 and Sonnet 5.6. Both read the recorded answers before they wrote any code, and both matched all 315 cases on the first comparison, after 7 and 6 minutes. Our own first version, written without this prompt, matched 234.

## 3. Build and replay

```sh
cd blood && blood build -o ../ledger-blood && cd ..
rust-anything app replay . --build "./ledger-blood"
```

```text
315/315 cases passed
```

Always build first. Rust Anything doesn't notice when your Blood code is newer than the program it starts.

## 4. Try inputs nobody recorded

When every case passes, give the port to a new session with this prompt:

```text
ledger.py was ported to Blood. The port is in blood/, and every recorded case
passes:
rust-anything app replay . --build "./ledger-blood"

We want to switch the Python version off. Where does the Blood version still answer
differently?

1. Write a script that runs both programs on thousands of random files and command
   lines and compares output, error text, exit code and written files. Use normal
   input and odd input: empty and broken files, other line endings, other column
   orders, odd numbers and dates, shortened and repeated options.
2. Write every kind of input that differs into DIFFERENCES.md, with one example and
   both answers.
3. Fix the causes in blood/. Build with: cd blood && blood build -o ../ledger-blood
4. Add one case for each cause to inputs.jsonl.
5. Run your script and the recorded cases again. Tell me what still differs.

Read first: blood guide, blood guide traps. Never change rust/app-cases.
```

We gave this prompt to a new Claude Code session with Opus 5.6, for our own Python port that had passed all 315 cases. It compared 5,000 random inputs, and **1,602 of them got a different answer, from 38 causes.** The session fixed every cause, added 35 cases and compared 20,000 more inputs without finding anything new. That took 21 minutes and cost $5.19 at list price.

Three of the 38:

| Input | Python | Our first port |
| --- | --- | --- |
| A sale on 10 March 1965 | week 10 | week 11 |
| Two columns named `amount` | takes the last one | took the first one |
| A file with old Mac line ends | prints the table | `missing column: amount` |

Four things still differ, and the session wrote them down: the text of a crash, the help text in a very narrow window, what happens when another program stops reading early, and output in another encoding than UTF-8.

## What a difference looks like

These two were in the first version of our Python tool, and nobody had planted them. A refund is split between four people:

```diff
- -201 cents each, 3 left over
+ -200 cents each, -1 left over
```

Python rounds a division down, Blood cuts it toward zero. `div_floor` and `rem_floor` do it like Python. And one total was a cent off:

```diff
- total        12     1,466.93
+ total        12     1,466.94
```

Since version 3.12, `sum()` in Python makes up for the small errors of floating point numbers. A plain loop doesn't.

## Ten lines Blood answers differently

We ran 83 short lines in their own language and in Blood. 73 of them can be written with Blood's standard library. These ten surprised us most, each with the Blood function that sounds the same:

| Your code | Answer | Blood |
| --- | --- | --- |
| `f"{0.125:.2f}"` in Python | `0.12` | `0.13` |
| `"abc".split("").length` in JavaScript | `3` | `1` |
| `"\u00a0a".trim().length` in JavaScript | `1` | `2` |
| `"ß".upper()` in Python | `SS` | `ß` |
| `"ΟΔΟΣ".toLowerCase()` in JavaScript | `οδος` | `οδοσ` |
| `9223372036854775807 + 1` in Python | one more | stops |
| `str(1e16)` in Python | `1e+16` | `1e16` |
| `{"a":1,"a":2}` through JavaScript's JSON | only `2` | both |
| `1.50` through JavaScript's JSON | `1.5` | `1.50` |
| `sum([0.1] * 10)` in Python 3.12 | `1.0` | a bit less |

One good surprise: Blood keeps the order of JSON keys, as JavaScript and Python do.

## What the check misses

- **It only knows the cases you recorded.** Four of the 21 mistakes showed up in a single case. Step 4 finds more, but it is still a test and not a proof.
- **It sends one request after the other.** Our Blood server passed all 251 cases. But while one client kept its connection open, the next one got no answer within two seconds. The original answered in 4 milliseconds.
- **It starts both programs in your project folder.** Our Blood server didn't start from another folder, because it looks for its data in the current one.
- **It doesn't read your Blood code.** It says nothing about speed, memory or safety.
- **`rust-anything gate` is for Rust ports only.** `app replay` is the check for Blood.

## Questions

### Does Rust Anything write the Blood code?

No. Your coding agent writes it. Rust Anything records the original, runs the port on the same cases and lists every difference, so the agent knows what to fix.

### Can I port a Rust program to Blood?

Yes. Build it first and record the finished program. A crash prints other words in Rust than in Blood, so add a rule that counts every crash text as the same:

```sh
rust-anything app record . --fresh data \
  --normalize 'crash=(?s)(\nthread .main. .*|blood trap: .*|blood failure: .*)' -- ./logstat
```

Our example matches in 354 of 354 cases with this rule, and in 346 without it.

### Can I check a single function?

Not directly. The commands for single functions expect a Rust crate. We put a thin one around a Blood library and it worked for two functions, but it needs Rust, C types and two builds for every change. Checking the whole program is easier.

### What happens when a new version of Blood comes out?

Your cases come from the original program, so you keep them. Update Blood, build again and replay. If the new compiler changed an answer, you see which one.

### Is this an official Blood tool?

No. Rust Anything is an open source project of its own and not affiliated with Anomaly, the makers of Blood. It is free and under the MIT license.

Next: [Record and replay](/docs/whole-apps/record-replay) · [Servers](/docs/whole-apps/servers) · [What breaks in Rust](/docs/migrate/what-breaks) · [Rewrite in Rust](/docs/migrate/rewrite-in-rust)
