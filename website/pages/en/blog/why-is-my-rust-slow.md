---
title: "Why is my Rust slower than my Python? 249 questions, sorted"
description: "I collected 249 public questions about slow Rust and sorted them by cause. Then I broke one program on purpose, to see what each mistake costs."
date: "2027-01-01"
image: /posts/why-is-my-rust-slow.jpg
---

# Why is my Rust slower than my Python?

**The most common reason is a debug build: quick to build, slow to run. Start your program with `cargo run --release`.**

I collected 249 public questions from people whose Rust was slower than their Python, C, JavaScript, Go, C++ or Java, or no faster, and sorted them by what it turned out to be. In 62 of them, one in four, it was the debug build. Against Python it was 22 of 63, one in three.

[One of them](https://users.rust-lang.org/t/22533) measured 3.79 seconds for Rust and 0.04 for Go. The path in the question already says `target/debug`. With a release build it was 0.03.

[The most read one](https://users.rust-lang.org/t/104107), with 52,300 views, is meaner. The author had built with `--release`, and then started the program with a plain `cargo run`. That builds it a second time, now without `--release`. The right command took it from 16.7 to 5.6 seconds, and a better inner loop to 2.2, a bit faster than Go.

## What it was

| The main reason | Questions |
| --- | ---: |
| A debug build | 62 |
| Bounds checks, or no SIMD | 24 |
| A slow library, or a slow version of one | 24 |
| Copies of text and lists | 23 |
| The Rust program did more work | 14 |
| Printing or writing without a buffer | 13 |
| Too many calls between Rust and Python or JavaScript | 12 |
| It was measured wrong | 10 |
| A slower algorithm or data structure | 8 |
| The other program was C inside | 6 |
| Threads waiting for each other | 6 |
| The default hash function | 5 |
| Something else | 29 |
| Nobody found out | 13 |

## What one mistake costs

I wrote a small program in Python and in Rust. It reads 500,000 lines of a log, finds the user and the time in each with a regular expression, adds them up and prints the slow ones. Then I broke the Rust version on purpose, one mistake at a time.

| Version | Time | Next to Python |
| --- | ---: | --- |
| Rust, done right | 0.09 s | 2.8 times faster |
| Rust, copies every text | 0.14 s | 1.8 times faster |
| Rust, `println!` for every line | 0.15 s | 1.6 times faster |
| **Python** | 0.25 s | |
| Rust, debug build | 1.09 s | 4.4 times slower |
| Rust, reads byte by byte without a buffer | 7.35 s | 30 times slower |
| Rust, searches a list instead of a map | 8.31 s | 34 times slower |
| Rust, builds the regex for every line | 29 s | 118 times slower |

Copies are what people warn you about first. Here they cost some time, but Rust stayed ahead of Python. The four at the bottom didn't, and none of them is a big mistake.

Two of the four are rare, though. Reading without a buffer and building something again for every line were the main reason in only 2 questions each.

## How to fix them

**The debug build.** Use `cargo run --release`. `cargo test` and the run button of your editor make a debug build too. For a Python package it's `maturin develop --release`.

**No buffer.** A plain `File` asks the operating system again for every little read. Python's `open` has a buffer, Rust makes you ask for it:

```rust
let mut log = BufReader::new(File::open(path)?);
```

It's the same for output. `println!` sends every line on its own. Printing three million lines into another program took 1.04 s with it, 0.44 s in Python and 0.04 s with a `BufWriter`. In a terminal Python sends every line on its own too.

**Something expensive inside the loop.** Build a `Regex` or an HTTP client once, before the loop. This one is easy to miss when you translate line by line, because `re.search(pattern, line)` is fine in Python. [It remembers the last patterns](https://docs.python.org/3/library/re.html#re.compile). Rust doesn't.

**The wrong list.** Searching a `Vec` looks at one item after the other, a `HashMap` goes straight to the right one. `remove(0)` moves all the other items one place forward: sending 300,000 items through a list this way took 3.56 s, through a `VecDeque` 0.003 s. And `text.chars().nth(i)` counts from the start every time.

**A slow library.** In 5 of the 24 questions it was the random number generator. The usual one is made for security, not for speed. Sometimes the version is just old: the checksum of 1 GB took 1.78 s with `sha2` 0.10 and 0.43 s with 0.11, and 0.39 s in Python. On my Mac's chip the old version doesn't use the special instructions for it unless you switch them on.

**Copies.** Against Python they were the main reason only 4 times, but they played a part in 15 of the 63 questions. Against Go they are the most common reason, 8 of 30. Look for `clone()`, `to_string()` and `collect()` inside the loop. When you read many lines, fill the same `String` again with `read_line`, and call `clear()` after every line.

**Work that the other program doesn't do.** In [one port](https://users.rust-lang.org/t/16535) the line that stops a search early got lost. With that line back, 4.7 seconds became 0.8, faster than the C++.

**The default hash function.** Rust's `HashMap` is protected against attackers who choose bad keys, and that costs time. If the keys are your own, take a simpler hash function: 0.09 s became 0.04 s in my test.

**Bounds checks.** Rust checks that `i` is inside the list every time you write `list[i]`. Such a check can also keep the processor from doing several calculations in one step, which is called SIMD. That's mostly a topic against C and C++, 17 of 24. Two tips you'll find everywhere did nothing in my simple loops with Rust 1.100: iterators instead of `list[i]`, and `0..n` instead of `0..=n-1`. The compiler does both by itself. But in a loop that can stop early, like a search, the iterator took 0.45 s instead of 0.67 s.

**Ask `cargo clippy` too.** It comes with Rust, and it warned me about two of the mistakes in the table: the regex inside the loop and the missing buffer.

## When it isn't your Rust

- **The other side may be C.** Python's `hashlib`, a regex in PHP and `zlib` in Node already run compiled code. So do NumPy and pandas. There is less left to win.
- **Your Rust may be called too often.** Every call from Python or JavaScript costs extra. In the 12 questions where this was the main reason, Rust got ahead only once, and only with long texts. Move the loop to Rust too, not only what's inside.
- **The measurement may be wrong.** A Mac checks a new program when it starts for the first time, which adds about 0.2 seconds here. So run it twice. And print the result, or the compiler may skip the work. Somebody else's [virus scanner](https://stackoverflow.com/questions/61512110) ignored Python and slowed down the Rust program.

## Does it end well?

Mostly. In 194 of the 249 questions somebody confirmed the fix. Where you can see how it ended, Rust was at least as fast as the other language in about two of three.

What's normal? In [ten programs](/docs/compare/rust-vs-python) that do the same in both languages, Rust was 2 to 103 times faster than Python, and once no faster.

So try these things first. And before you rewrite the next program, look at where its time goes. [Rust Anything](/docs/introduction/quick-start) does that for you: `rust-anything worth-it . -- python app.py` runs your program and shows how much of the time Rust could win at all.

## How I counted

The questions are from the Rust forum (129), Stack Overflow (105) and three smaller places, from 2014 to 2026. I searched for words like "slower" and for typical mistakes like "forgot --release". So the numbers say what people stumble over, not how often Rust is slow.

Claude read the questions and noted the cause with a quote. A second Claude sorted 60 of them without seeing those notes and named the same main reason for 55. On how it ended the two agreed for only 42 of the 60, so "two of three" is a rough number.

[The list with all 249 and the test programs](https://github.com/erkamyaman/rust-anything/tree/main/evals/slow-rust) are on GitHub. I measured with Rust 1.100.0 and Python 3.15.0 on a MacBook with an M4 chip.
