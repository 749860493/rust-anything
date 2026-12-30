---
title: Is a Rust rewrite worth it? One in three of my 32 ports wasn't
description: "I had AI agents port 32 functions to Rust and measured each one. A Python function got 20x faster, a TypeScript one 2.8x slower. The bill, the failures, and what to check first."
date: "2026-12-30"
image: /posts/is-a-rust-rewrite-worth-it.png
---

# Is a Rust rewrite worth it? One in three of my 32 ports wasn't

Everyone shows you the port that got 20x faster. I wanted to see the other ones too.

So I had AI agents port 32 functions to Rust, and I measured every single one:

- 21 were right and faster.
- 5 were right, but slower than before.
- 6 didn't pass my checks.

That's 11 of 32 that didn't pay off, and these were small functions.

![Time per call after a port to Rust, trip included. Checksum in Python 20x faster, edit distance in Ruby 13 to 20x faster, title case in Python 3x faster, edit distance in TypeScript 2x faster, number range in Go 1.2x faster, URL slug in TypeScript 1.3x slower, cutting a text in TypeScript 2.8x slower.](/posts/is-a-rust-rewrite-worth-it.png)

## What I did

I took 16 functions from small Python, TypeScript, Ruby, Java and Go files: counting words, a checksum, cutting a text to a length, things like that. Claude Code ported each one twice, once with Haiku 5.5 and once with Sonnet 5.5.

[Rust Anything](/docs/introduction/what-is-rust-anything), the open source tool I make, first recorded what each original answers, for 216 to 1,236 calls per function. Then the agent had three tries to write Rust that gives the same answers. A port only counts when every recorded call matches and it also passes a final check with inputs the agent hasn't seen.

I measured the time per call from the original language. So the trip to Rust and back is included.

## 20x faster, and slower than before

| Function | µs before | µs in Rust | Result |
| --- | ---: | ---: | --- |
| Checksum, Python | 7.1 | 0.36 | 20x faster |
| Edit distance, Ruby | 12.6 | 0.6 to 0.9 | 13 to 20x faster |
| Title case, Python | 1.1 | 0.37 | 3x faster |
| Edit distance, TypeScript | 1.1 | 0.5 | 2x faster |
| Number range, Go | 0.74 | 0.63 | 1.2x faster |
| URL slug, TypeScript | 0.29 | 0.37 | 1.3x slower |
| Cut a text, TypeScript | 2.4 | 6.5 | 2.8x slower |

That's the time for one call, and a µs is a millionth of a second. All of this ran on my Mac, an Apple M4.

It was the same tool and the same two models every time. What decides is the function.

**Python and Ruby win big when they work through single characters or numbers.** They're slow at that, and Rust isn't.

**The same work from TypeScript got about 2x.** Node already turns it into fast machine code.

**Tiny functions lose.** Even the fastest trip to Rust and back took about 0.2 µs, however little there was to do.

The last row looks strange, because 2.4 µs is a lot for cutting a text. Most of my test inputs for it are wrong on purpose, and errors are slow. With normal texts it's worse: cutting one to 20 letters takes Node 0.03 µs, and through Rust it took 0.58 µs. That's 17x slower. The Rust code is fine, the trip just costs more than the work.

## One Hindi syllable stopped three ports

Six ports didn't pass. Two of them had every answer right, but the code wasn't formatted. That one is on me, I hadn't allowed the agents to run the formatter. One couldn't tell `2` from `2.0` in Python.

The other three all failed on the same call. The text had कि in it, one Hindi syllable: the letter क with the vowel sign ि.

The original splits a text into words with a regular expression. Everything that isn't a letter or a number ends a word. For TypeScript and Java this vowel sign isn't a letter, so the word ends after क. In Rust the agents wrote `is_alphabetic()`. That says yes to the vowel sign, and कि stays in one piece.

In TypeScript, 316 of 317 calls were the same. Two different models made this mistake, in two languages. I wouldn't have seen it by reading the code.

## The whole bill was $6.96

All 32 ports together used 50 million tokens. At list prices that's $6.96. The cheapest port cost 2 cents, the most expensive one 64 cents.

So tokens aren't what makes a rewrite expensive. Someone has to read the Rust, build it for every platform, and look after two languages. You pay for that with the slow ports too.

These were single functions from files of 53 to 122 lines. I haven't measured anything bigger this way, so don't multiply the numbers by the size of your app.

## Three questions before you start

1. **How much of the run is this function?** If it's 10% of the time, your program can get at most 1.11x faster, even if Rust took no time at all. The [calculator](/docs/migrate/speedup-calculator) does this for your numbers.
2. **How long does one call take?** If it's less than half a µs, leave it where it is. Or move the whole loop that calls it.
3. **What will you compare with?** Record real inputs, and strange ones too. I never typed कि. The tool makes up odd texts, and that one found the bug.

One command answers the first question. It runs your program once, it's free, and nothing leaves your computer:

```sh
npx rust-anything@latest worth-it . -- python3 bench.py
```

Sometimes it says "keep the original". That's the answer that saves you the most.

If it says "worth a closer look", you know the limit, but not what you'll really get. That's what I built [Pro](/pro#sample-answer) for. It gives you a realistic range for your own numbers, based on ports like these, and what the tokens will probably cost.

The 16 functions and the script that ran all of this are [on GitHub](https://github.com/erkamyaman/rust-anything/tree/main/evals/assess), so you can repeat it with your own model.
