---
title: Java to Rust migration
description: What a Java service gains in Rust, measured on the same service with the same requests, what breaks on the way, and when to keep Java.
---

# Java to Rust migration

**Memory is the best reason to move a Java service to Rust. Speed alone rarely is.** The JVM turns busy code into machine code while it runs, so a warm Java service is already fast. It pays for that with memory: the runtime itself, a header on every object, and spare room for the garbage collector.

Amazon made this a topic in December 2026. An AWS executive said the company uses AI to rewrite Java software in Rust, because memory got scarce. By the executive's numbers the language alone saves 10 to 30% of the memory, and some services need up to 90% less after further tuning ([Yahoo Finance, quoting The Information](https://finance.yahoo.com/technology/ai/articles/ai-software-rewrites-cut-dram-145234490.html)).

Google has a similar plan for Bazel, its build tool. The team wants to replace the Java code with Rust piece by piece and hopes to save half of the peak memory on builds that mostly hit the cache. The Java version stays as the reference for what is right until the end ([Bazel issue 32824](https://github.com/bazelbuild/bazel/issues/32824)). That is a plan from November 2026, not a result.

## Good and bad reasons

| Reason | Is Rust likely to help? |
| --- | --- |
| Many copies of a small service, and memory decides how many fit on a machine | Yes. Set a smaller heap first, see below |
| Short-lived processes, such as functions and command line tools | Yes. Rust has no runtime to start |
| Garbage collector pauses | Perhaps. Try ZGC first |
| One slow method | Usually not. A call from Java into Rust costs more than most methods |
| Java feels old | No |

What other teams got is on the [list of Java, Kotlin and Scala programs that moved to Rust](/docs/migrate/rewritten-in-rust#from-java%2C-kotlin-and-scala), with a link to every source.

## What we measured

We wrote a small product service in Java 21 for this page: 335 lines and no framework, with all products in memory. Claude Code rewrote it in Rust. Both Rust versions below gave the same answer as Java to all 536 recorded requests. Then every version got the same traffic on a MacBook with an M4 chip.

### Memory

| Version | 1,000 products | 200,000 products |
| --- | --- | --- |
| Java, default settings | 253 MB | 911 MB |
| Java, small heap | 105 MB | 234 MB |
| Rust, translated one to one | 7 MB | 126 MB |

That is the highest value under traffic. The less data a service holds, the more of its memory is the JVM itself, and the more Rust saves. The small service also started in 17 ms instead of 155 ms.

### Speed

| Version, with 200,000 products | CPU time for 1,000 requests | Requests per second, at most |
| --- | --- | --- |
| Java, default settings | 2.5 s | 2,300 |
| Java, small heap | 2.8 s | 700 |
| Rust, translated one to one | 2.0 s | 3,700 |
| Java, with a better search | 0.9 s | 32,400 |
| Rust, with a better search | 0.6 s | 40,300 |

- **Translating line by line saved about a fifth of the CPU time.** With 1,000 products Java even took more requests per second than this translation, 121,000 against 108,000.
- **The big win was an idea.** One AI rewrite sorted all products by name once, at the start. The original sorts the hits again for every search. We gave Java the same idea, and it took 14 times as many requests, without a line of Rust.
- **Rust kept the idea small.** The better search needed 1,053 MB in Java and 123 MB in Rust.

Each number is the middle one of three to six runs, and the CPU time was taken at 300 requests a second. The Mac had other work to do as well, so ignore small differences.

## Try a smaller heap first

Without settings, a JVM may use a quarter of the machine's memory for its heap, and with 200,000 products ours took 911 MB in all. With `-XX:+UseSerialGC -Xmx160m` the same program stayed at 234 MB and answered as fast as before at 300 requests a second. The price is the limit: 700 requests a second instead of 2,300. At 128 MB the garbage collector hardly stopped, and the slowest 1% of the answers took two seconds.

With 1,000 products, `-Xmx32m` was enough and cost 9% of the top speed.

So compare Rust with a Java service that has the right heap. Here the setting saved 677 of 911 MB, and the move to Rust another 108 MB. For the small service it was 148 MB, and then another 98 of the 105 MB that were left.

## Can an AI agent do it?

We gave the Java folder to Claude Code four times, without the recording.

| Model | Same answers | Different, of 3,000 random requests | Time | Cost |
| --- | --- | --- | --- | --- |
| Sonnet 5.6 | 536 of 536 | 0 | 3&nbsp;min | $0.55 |
| Haiku 5.5 | 535 of 536 | 102 | 11&nbsp;min | $0.63 |
| Opus 5.6 | 536 of 536 | 0 | 11&nbsp;min | $2.13 |
| Opus 5.6, told to match Java exactly | 536 of 536 | 0 | 12&nbsp;min | $3.44 |

Sonnet could not compile its version in our closed test folder, and said so. It was right at the first try, but nobody could know that before the replay. Haiku's version differs on odd input only, such as Arabic digits in a product number. This was a small service without a database. Expect more work on a real one.

## Path A: a whole service

Start here. The Java program runs as its own process, so no call has to cross from Java into Rust.

```sh
rust-anything app record . --http --inputs requests.jsonl -- java -jar app.jar
rust-anything app replay .                                     # the Java service must pass 100%
rust-anything app replay . --build ./target/release/app        # does the Rust answer the same?
```

`requests.jsonl` holds one request per line, such as `{"name":"mug","method":"GET","path":"/search?q=mug"}`. The recorder adds traps of its own. It tells the server its port in the `PORT` variable, or where you write `{port}` in the command. Use a copy with test data, because recording really runs the service.

Too big for one step? `rust-anything app front-door .` writes a Rust program that forwards every request to Java. Then you move one route at a time. The [incremental rewrite guide](/docs/migrate/incremental-rewrite) has the steps.

## Path B: one package, called from Java

```sh
rust-anything bridge . src/main/java/com/example/pricing
rust-anything record rust/pricing-rs
rust-anything build rust/pricing-rs       # after you ported the functions in src/port.rs
rust-anything diff rust/pricing-rs
rust-anything bench rust/pricing-rs
```

The unit is a package of `public static` methods, called through JNI. In our test on JDK 21 all 4,492 recorded calls matched, but one call was 5.6x **slower** than in Java. A batch on 4 cores was slower too: 24.7 ms in Rust, 9.8 ms in Java. Choose this path only for methods that do a lot of work per call, and stop when `bench` says no.

## What usually breaks

| Java | The easy Rust version |
| --- | --- |
| `String.format("%.2f", 0.125)` is `0.13` | `format!("{:.2}", 0.125)` is `0.12` |
| `Math.round(-2.5)` is `-2` | `(-2.5_f64).round()` is `-3` |
| `"a,b,,".split(",")` has 2 parts | `split(',')` has 4 |
| `"" + 1e7` is `1.0E7` | `10000000` |
| `Integer.parseInt("٧")` is `7` | An error |
| `1.10` and `1.1` are not `equals` as `BigDecimal` | Equal in `rust_decimal` |
| A `HashMap` keeps the same order in every run | A new order in every run |
| `Integer.MAX_VALUE + 1` wraps | Panics in debug builds |
| `For input string: "abc"` reaches the client as the error text | Your own words |

We ran every line. More of them, from eight languages: [40 differences](/docs/migrate/what-breaks).

The order of a `HashMap` can matter even when you never print it. Our monthly report adds up prices as `double`, and the last digits of a sum depend on the order of the numbers.

## Record on the right language setting

Java formats numbers and changes letter case by the language setting of the machine. We ran the same Java program in English and in Turkish, and 20 of the 536 answers changed. A search for `MINI` found 12,497 products in English and none in Turkish. This is one line of the monthly CSV report:

```text
2024-01,6184,381833179.37,33.5%    # English
2024-01,6184,381833179,37,33,5%    # Turkish
```

In Turkish, `"MINI".toLowerCase()` is `mını`, without the dots, and the decimal comma turns four columns into six. The Rust versions answer the same on every machine. So record with the settings of your production server, and decide which answer is the right one.

## Questions

### Is Rust faster than Java?

A little, in our test. A one-to-one translation needed 2.0 s of CPU time for 1,000 requests and Java 2.5 s. With the same better search in both, it was 0.6 s and 0.9 s. With little data Java even took a few more requests per second than the translation. Measure your own service before you promise a number.

### How much memory does a Java service save in Rust?

Ours went from 253 MB to 7 MB with 1,000 products, and from 911 MB to 126 MB with 200,000. A smaller Java heap alone got it to 105 MB and 234 MB. The JVM's own memory goes away completely. The memory for your data only gets smaller.

### Can AI convert Java to Rust?

A small service, yes. Three of our four versions answered all 536 recorded requests like Java at the first try. The part that is left is proof, and that is what recording is for.

### Does this work with Spring Boot?

`app record` starts any server by its command and only sees requests and answers, so Spring Boot is fine for path A: `-- java -jar app.jar --server.port={port}`. We have not ported a Spring Boot app ourselves, and our numbers come from a service without a framework.

### Should I try GraalVM native image first?

If the start time or a small footprint is your only reason, yes. It keeps your Java code. We have not measured it.

### Which Java versions work?

Any version for a whole service. The bridge for a single package needs JDK 17 or newer.

## Where Pro helps

Everything on this page is free. [Rust Anything Pro](/pro#lookup) looks up the Rust crate for each Java library you import and tells you what behaves differently. Its skills for [HTTP services](/pro#port-web-server) and [database access](/pro#port-database-layer) apply to Java too. Its speedup range needs at least five recorded functions in a language, and Java does not have them yet. For Java it answers "not enough evidence" instead of guessing.

Next: [Rewrite in Rust](/docs/migrate/rewrite-in-rust) · [Java reference](/docs/languages/java) · [Check HTTP parity](/docs/migrate/http-server-parity) · [Incremental rewrite](/docs/migrate/incremental-rewrite)
