---
title: Fuse.js slow on a big list? I measured what helps
description: "Fuse.js performance, measured: one search in 10,000 items took 77 ms. Two settings halved that, others did nothing, and scoring in Rust took 2.4 ms."
date: "2026-12-29"
image: /posts/fuse-js-slow-on-a-big-list.png
---

# Fuse.js slow on a big list? I measured what helps

[Fuse.js](https://www.fusejs.io) finds things even when people misspell them. On a short list it feels instant. In a list of 10,000 books, one search took 77 ms on my Mac, and a search box may do that on every key press.

I measured the settings one by one. I also ported the scoring to Rust. The short version:

- `threshold: 0.3` and one key for the full name took it down to 35 ms, and it found names better.
- `limit`, `includeMatches` and a saved index didn't make searches faster.
- In Node, scoring in Rust took 2.4 ms on ten cores, with the same results.

![One Fuse.js 7.5 search in 10,000 books on an Apple M4, average of six searches: 77 ms with the default settings, 35 ms with two settings changed, 14 ms with Rust on one core and 2.4 ms with Rust on ten cores.](/posts/fuse-js-slow-on-a-big-list.png)

## Why it gets slow

For every search, Fuse.js scores every text of every item. It has an index, but that's a prepared copy of your texts. A search can't skip anything.

My test list is made up: 10,000 books with a title, a first name, a last name and one to three tags. That's 50,071 texts per search. With 1,000 books a search took 7.7 ms, with 50,000 it took 384 ms.

Longer queries are slower too. `mango` took 30 ms, `apple banana cherry` took 174 ms. Fuse.js 7.5 [reads each text once more for every typo it allows](https://www.fusejs.io/performance.html), and a longer query may have more typos.

All times are from Fuse.js 7.5.0 and Node 24 on an Apple M4: the average of six searches, best of several runs.

## Change the threshold first

`threshold` says how different a match may be. The default is 0.6, and that lets a lot through. I searched for "mango", which is in 499 of the books, and for "glacer", a typo of glacier, which is in 484.

| Threshold | One search | mango finds | glacer finds |
| --- | ---: | ---: | ---: |
| 0.6 (default) | 77 ms | 6,967 | 1,981 |
| 0.4 | 54 ms | 995 | 478 |
| 0.3 | 40 ms | 499 | 419 |
| 0.2 | 30 ms | 480 | 265 |
| 0 | 10 ms | 275 | 0 |

With 0.3, "mango" found exactly the 499 books that have the word, in about half the time. If typos matter more to you, take 0.4. At 0 it finds no typos, and only texts that start with your word.

## Put the full name into one key

Fuse.js compares the whole query with each key on its own. My books had the first name in one key and the last name in another. So "ursula le guin", spelled correctly, found nothing at 0.4 or below.

One key for the full name fixes that:

```js
const fullName = ({ author }) =>
  `${author.firstName} ${author.lastName}`

const fuse = new Fuse(books, {
  threshold: 0.3,
  keys: [
    { name: 'title', weight: 2 },
    { name: 'author', getFn: fullName },
    'tags'
  ]
})
```

Now even "ursla le guin" finds all 64 books by Ursula Le Guin and nothing else. With the default settings it found 903 books, and the first one of hers was in place 29. If you spell the name right, her 64 books come first, then close names like Ursula Leckie.

It's faster too, because there's one key less to score. Together with the threshold, a search took 35 ms.

## What didn't help

- **`limit: 10`** took 76 ms. Fuse.js still has to score every text to know which ten are the best. Set it anyway: its own [React guide](https://www.fusejs.io/articles/using-fuse-with-react.html) says that with large lists the slow part is usually drawing the results.
- **`includeMatches: true`** took 79 ms and **`ignoreLocation: true`** took 73 ms.
- **A saved index** can only help when your program starts, and in 7.5.0 it didn't. Building the index for 10,000 books took 4 ms, loading a saved one took 7 ms.

Two things help without any setting. Wait until people stop typing before you search. And search a shorter list if you can: if someone already picked a category, filter by it first.

## The worker, and Fuse.js 7.6

If you search in the browser, look at [FuseWorker](https://www.fusejs.io/web-workers.html). It splits the list over several Web Workers, so the page doesn't freeze while it searches. For 100,000 documents, its docs give 6.3 seconds without it and 1.9 seconds with four workers. It can't take a `getFn`, so put the full name into your data first.

The next version, 7.6, is in beta. It reads each text once, not once per typo. Its [release notes](https://github.com/krisk/Fuse/releases/tag/v7.6.0-beta.4) say fuzzy search is 2.1 to 5.7 times faster, with the same results at normal settings. I haven't measured it yet.

## Scoring in Rust

In Node there's one more way. I ported the scoring to Rust with Claude Code. Fuse.js still builds the index, Rust scores it on all cores, and the rest of your code stays the same. It isn't on npm. You build it once from [the repository](https://github.com/erkamyaman/fuse-rs), then you change one line:

```js
// was: import Fuse from 'fuse.js'
import Fuse from 'fuse-rs'
```

| Books | Fuse.js 7.5.0 | Rust, one core | Rust, ten cores |
| ---: | ---: | ---: | ---: |
| 1,000 | 7.7 ms | 1.4 ms | 0.3 ms |
| 10,000 | 77 ms | 14 ms | 2.4 ms |
| 50,000 | 384 ms | 69 ms | 18 ms |

That's with the default settings. For 10,000 books it's 5 times faster on one core and 32 times on ten. With the two settings from above it took 8 ms on one core and 1.2 ms on ten. If your server is busy, look at the one-core number, because the other cores have work of their own.

You get the same books in the same order with the same scores. I ran 25,938 searches in both versions, and all of them were equal. There were still two bugs:

- **A list that changed but didn't get longer.** My code noticed changes by the length of the list. Take one book out, put another one in, and the length is the same, so the next search used the old list. My check did change the list, but it searched after every single change. A new Claude Code session found this when I asked it [the question from my last post](/blog/python-to-rust-port-still-wrong).
- **Two copies of the package in one program.** Node crashed while loading the second one. Comparing results can't show that. A longer check found it.

Both are fixed. The check now runs 29,938 searches, with up to four changes in a row, and loads a second copy. All of them are equal on Node 24. On Node 22 the last digit of some scores is different.

## When Rust isn't worth it

- **Your list is short.** 1,000 books took 8 ms in plain JavaScript.
- **You search in the browser.** The port only runs in Node.
- **Your list changes before every search.** Rust copies the list again after each change. A new list and one search took 35 ms with Fuse.js and 15 ms with Rust.
- **You use extended search, `includeMatches` or your own `sortFn`.** The port hands those to Fuse.js, so they don't get faster.
- **You can wait for 7.6.** If it's as fast as its notes say, much of the gain on one core is gone.

## Measure your own search

```js
console.time('search')
const results = fuse.search(query)
console.timeEnd('search')
```

If the number is small, the slow part is somewhere else. If it's big, start with the threshold and the keys.

For your own code there's [`worth-it`](/docs/concepts/worth-it). It runs your program once and tells you whether a Rust port could pay off or whether to keep the original. It looks at your code, not at libraries like Fuse.js. It's part of [Rust Anything](/docs/introduction/quick-start), the free, open source tool I did this port with:

```sh
rust-anything worth-it . -- node app.js
```

The benchmark that makes my test list is [in the repository of the port](https://github.com/erkamyaman/fuse-rs/blob/main/verify/bench.mjs).
