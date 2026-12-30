---
title: "Java to Rust with AI: 3 minutes, 55 cents, and what it saved"
description: "Amazon rewrites Java services in Rust with AI to save memory. I tried it on a small service and measured memory, CPU time and four AI models. One bug was in the Java."
date: "2026-12-30"
image: /posts/java-to-rust-with-ai.png
---

# Java to Rust with AI: 3 minutes, 55 cents, and what it saved

Memory got scarce, so Amazon is rewriting Java software in Rust, with AI. One of its executives said the new language alone saves 10 to 30% of the memory, and much more after tuning ([Yahoo Finance](https://finance.yahoo.com/technology/ai/articles/ai-software-rewrites-cut-dram-145234490.html)).

I wanted to see that on my own Mac. So I had Claude Code write a small Java service, and then rewrite it in Rust four times. This is what I measured:

- The cheapest rewrite took 3 minutes and $0.55. The agent never compiled it, and still all 536 answers I checked were right.
- With 1,000 products in it, the service needs 253 MB in Java and 7 MB in Rust. With 200,000 products it's 911 MB and 126 MB.
- Rust alone saved only a fifth of the CPU time. A better idea made the service 14 times as fast, and Java can have that idea too.
- One bug was in the Java, and it only shows up on a Turkish computer.

![Memory of the same small service with the same requests. Java takes 253 MB, Java with a small heap 105 MB, Rust 7 MB.](/posts/java-to-rust-with-ai.png)

## The service

It's a product catalog: 335 lines of Java 21, no framework, all products in memory. It finds a product, searches names, calculates a price with coupon, tax and shipping, and writes a monthly report as CSV. Boring on purpose.

Before any rewrite I recorded what it answers. I prepared 236 requests, and [Rust Anything](/docs/introduction/what-is-rust-anything), the open source tool I make, added 300 mean ones: empty values, dates that don't exist, letters where a number belongs. That's 536 requests with their exact answers. The agents never got to see them.

## Four rewrites

| Model | Same answers | Time | Cost |
| --- | ---: | ---: | ---: |
| Sonnet 5.6 | 536 of 536 | 3 min | $0.55 |
| Haiku 5.5 | 535 of 536 | 11 min | $0.63 |
| Opus 5.6 | 536 of 536 | 11 min | $2.13 |
| Opus 5.6, told to match Java exactly | 536 of 536 | 12 min | $3.44 |

Sonnet was done first. Its last message said:

> It has not been compiled, run or compared with the Java service

My test folder didn't let it run the compiler. So I compiled it myself and replayed the recording. 536 of 536. Then I sent 3,000 random requests to both programs, and every answer was the same.

That's impressive, and it's also the problem. Before the replay, nobody could have told me if this code was right. Haiku's version looked just as good, and it told me it had checked itself. It gave another answer to 102 of the 3,000 random requests, all of them odd ones: a date like `+10000-01-01`, digits from another alphabet, or a different error text.

## What it saved

I gave each version the same traffic, once with 1,000 products and once with 200,000. This is the most memory each one took:

| Version | 1,000 products | 200,000 products |
| --- | ---: | ---: |
| Java, default settings | 253 MB | 911 MB |
| Java, small heap | 105 MB | 234 MB |
| Rust, by Sonnet | 7 MB | 126 MB |

**7 MB is the number to remember.** Many services don't hold much data themselves. There the memory is mostly Java's own, and in Rust that part is just gone. The answers were the same here too, for all 6,714 different requests I sent.

But look at the second row too. Java takes a lot of memory because it's allowed to. With 200,000 products one line, `-XX:+UseSerialGC -Xmx160m`, saved 677 MB, and the rewrite another 108. That line has a price: the service can only take a third of the traffic.

## What made it fast was an idea

| Version, with 200,000 products | CPU time for 1,000 requests | Requests per second, at most |
| --- | ---: | ---: |
| Java | 2.5 s | 2,300 |
| Rust, by Sonnet | 2.0 s | 3,700 |
| Java, with Opus' idea | 0.9 s | 32,400 |
| Rust, by Opus | 0.6 s | 40,300 |

Sonnet translated line by line, and Java is already good at running those lines. That saved a fifth.

Opus did something else. My Java sorts the results by name for every search. Opus sorted all 200,000 products by name once, at the start. After that a search only has to put positions in order, and numbers are quick to sort.

So I had the same idea put into the Java. 32,400 requests a second instead of 2,300, no Rust needed. Rust was still a bit faster, and it needed 123 MB for it. Java needed 1,053 MB.

## The bug was in the Java

I live in Istanbul, so I started the same Java program once more with Turkish settings. 20 of the 536 answers changed.

Search for `MINI`. In English it finds 12,497 products. In Turkish it finds none.

Java's `toLowerCase()` uses the language of the computer. In Turkish, the small letter for `I` is `ı`, without a dot. So the service looks for `mını`, and nothing is called that.

The monthly report broke too:

```text
2024-01,6184,381833179.37,33.5%    # English
2024-01,6184,381833179,37,33,5%    # Turkish
```

Turkish writes decimals with a comma. Four columns are six now.

Opus and Haiku both warned me in their summaries that Java's answers depend on the language of the machine. The Rust versions give the same answers everywhere. So record on a computer that's set up like your real server. If you don't, you get a perfect copy of the wrong answers.

## What I'd do with a real service

1. **Give Java a smaller heap.** It's one line, and here it saved more than half of the memory.
2. **Fix the slow part in Java.** You need no rewrite for a better idea.
3. **Then record it, and let an agent write the Rust.** That's worth it when you run many copies of a small service and memory decides the bill.

## What I didn't measure

My service has no framework and no database. I haven't tried this with Spring Boot, and I haven't compared it with GraalVM's native image. All numbers come from one Mac with an M4 chip that had other work to do. Each one is the middle of at least three runs.

Recording and replaying is free. The [Java guide](/docs/migrate/java-to-rust) has the commands, the rest of the numbers and nine things that usually break on the way. And if you use Java libraries, [Pro](/pro#lookup) tells your agent which Rust crate replaces each one, and where it behaves differently.
