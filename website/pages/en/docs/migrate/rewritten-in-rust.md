---
title: "Programs rewritten in Rust: 21 cases with numbers"
description: Apps and services rewritten in Rust, what their makers measured, how long it took, and four that went another way. Every case links to its source.
---

# Programs rewritten in Rust

**Seventeen programs that moved to Rust, and four that left it, dropped it or chose another language.** Each row says what the makers published and links to it. None of them used Rust Anything ([these twelve did](/docs/real-world/by-others)). Checked on 28 December 2026.

## Servers and cloud services

| Program | Before | What came out of it |
| --- | --- | --- |
| [Messages API](https://www.anthropic.com/research/migrating-api-to-rust), Anthropic, 2026 | Python | About 70% less CPU per request, and answers start about 20% sooner. The first version of the core took about a week, matching live traffic took months |
| [FL2 proxy](https://blog.cloudflare.com/20-percent-internet-upgrade/), Cloudflare, 2025 | NGINX (C) and Lua | Less than half the CPU, and sites answer 10 ms faster at the median. More than 100 engineers worked on it |
| [Pingora](https://blog.cloudflare.com/how-we-built-pingora-the-proxy-that-connects-cloudflare-to-the-internet/), another Cloudflare proxy, 2022 | NGINX (C) and Lua | About 70% less CPU and 67% less memory for the same traffic |
| [Feature flags](https://posthog.com/blog/even-faster-more-reliable-flags), PostHog, 2025 | Python (Django) | The same traffic costs about $2,800 a month instead of $8,800. 99 of 100 answers now arrive within 85 ms, before it was 904 ms |
| [Counter Service](https://engineering.grab.com/counter-service-how-we-rewrote-it-in-rust), Grab, 2025 | Go | 4.5 CPU cores instead of 20 for the same traffic, but the slowest answers got no faster |
| [Figma's document server](https://www.figma.com/blog/rust-in-production-at-figma/), 2018 | TypeScript | Turning documents into bytes got over 10x faster. Only that part moved, the plan to rewrite the whole server was dropped |
| [Adjudicator](https://www.allthingsdistributed.com/2025/05/just-make-it-scale-an-aurora-dsql-story.html), part of Amazon Aurora DSQL, 2025 | Kotlin | 30,000 transactions per second after a few weeks. Years of tuning had brought the Kotlin version to 3,000 |

## Tools for developers

| Program | Before | What came out of it |
| --- | --- | --- |
| [Bun](https://bun.com/blog/bun-in-rust), owned by Anthropic, 2026 | Zig, 535,496 lines | 2% to 5% faster, and 128 old bugs are gone. AI agents ported it in 11 days for about $165,000. The port brought 19 new bugs, since fixed |
| [Vite 8](https://vite.dev/blog/announcing-vite8), 2026 | Rollup (TypeScript) and esbuild (Go) | The new bundler is 10 to 30 times faster than Rollup and about as fast as esbuild. One company's build went from 46 to 6 seconds |
| [fish shell](https://fishshell.com/blog/rustport/), 2024 | C++, 57,000 lines | Usually slightly faster. Planned as half a year, it took almost two years |
| [Static analyzer](https://www.datadoghq.com/blog/engineering/how-we-migrated-our-static-analyzer-from-java-to-rust/), Datadog, 2024 | Java | Three times the speed and a tenth of the memory. The move took one month instead of the planned three |

## Operating systems, browsers and apps

| Program | Before | What came out of it |
| --- | --- | --- |
| [Binder](https://github.com/torvalds/linux/commit/fd2bc059ed466bdd95347a4f7891d150d94e7de2), Linux and Android, 2026 | C | About the same size and speed in the [first tests](https://lkml.iu.edu/hypermail/linux/kernel/2311.0/00612.html). Linux 7.4 removed the C version |
| [`ls`, `cp` and the other basic commands](https://discourse.ubuntu.com/t/an-update-on-rust-coreutils/80773), Ubuntu, 2025 and 2026 | C | The Rust versions became the default in 25.10. A security check found 113 issues, so `cp`, `mv` and `rm` only [moved in 26.10](https://documentation.ubuntu.com/release-notes/26.10/) |
| [Stylo](https://hacks.mozilla.org/2019/02/rewriting-a-browser-component-in-rust/), Firefox, 2017 | C++, about 160,000 lines | [About 85,000 lines](https://blog.rust-lang.org/2017/11/14/Fearless-Concurrency-In-Firefox-Quantum/). 51 of the part's 69 security bugs could not have happened in Rust, but the rewrite brought one old bug back |
| [wamedia](https://engineering.fb.com/2026/01/27/security/rust-at-scale-security-whatsapp/), WhatsApp, 2026 | C++, 160,000 lines | 90,000 lines with tests. Meta reports better speed and less memory, without numbers |
| [Sync engine](https://dropbox.tech/infrastructure/rewriting-the-heart-of-our-sync-engine), Dropbox, 2020 | Python | It took four years. Dropbox calls it an excellent idea for itself and a terrible one in many other places |
| [GotaTun](https://mullvad.net/en/blog/announcing-gotatun-the-future-of-wireguard-at-mullvad-vpn), Mullvad VPN, 2025 | Go | On Android, the crash rate that users notice fell from 0.40% to 0.01% in the first weeks |

## The ones that went another way

| Program | Before | What happened |
| --- | --- | --- |
| [curl with hyper](https://daniel.haxx.se/blog/2024/12/21/dropping-hyper/), 2024 | An optional HTTP part in Rust | Removed after four years. It was about 95% done, but no users asked for it and almost no developers could work on it |
| [Prisma](https://www.prisma.io/blog/from-rust-to-typescript-a-new-chapter-for-prisma-orm), 2025 | Query engine in Rust | Moved to TypeScript. Reading 25,000 records went from 185 to 55 ms, because the data no longer has to cross between two languages |
| [TypeScript 7](https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/), 2026 | TypeScript | Microsoft [chose Go](https://github.com/microsoft/typescript-go/discussions/411) for it. Full builds are typically 8 to 12 times faster |
| [Architect of Ruin](https://deadmoney.gg/news/articles/migrating-away-from-rust), a game, 2025 | Rust with Bevy | Rewritten in C# with Unity in about six weeks. Trying out ideas was slow, and engine updates kept breaking things |

## What the list teaches

- **Less CPU and memory is the most common gain.** Faster answers are not guaranteed. Grab saved three quarters of its cores and got no faster.
- **It is not only the language.** Cloudflare says the biggest reason is that the new system does less work. PostHog also took work away from the database.
- **Checking takes longer than writing.** Anthropic's version passed about 98% of its tests while only about a quarter of the inputs matched on live traffic. [These 40 lines](/docs/migrate/what-breaks) show how that happens. A full rewrite also takes longer than planned: fish expected half a year and needed almost two.
- **Crossing between two languages costs time.** Anthropic, Cloudflare and Prisma all write about it. It is also why our port of the tiny [`ms` library](/docs/real-world/vercel-ms) is slower than the original.
- **Speed is not the only reason.** WhatsApp moved for security and Mullvad to stop crashes.

## Before you add yours

Measure first. This runs your program once and says which part is worth moving, and the answer can be "keep the original":

```sh
npm install -g rust-anything
rust-anything worth-it . -- python3 bench.py
```

Put the result into the [speedup calculator](/docs/migrate/speedup-calculator) to see what the whole program would gain. If it still looks good, [move one piece at a time](/docs/migrate/rewrite-in-rust) and compare each piece with the old code.

## Questions

### Is a program always faster after a rewrite in Rust?

No. Grab's service got no faster, and Bun, which was already fast in Zig, gained 2% to 5%. Most of the big jumps came from Python, Java, Kotlin and TypeScript.

### Has anyone gone back from Rust?

Yes. Prisma moved its query engine to TypeScript, the makers of Architect of Ruin went to C#, and curl removed its optional Rust part.

### Were any of these written by AI?

At least two. AI agents wrote the Rust version of Bun and the first version of Anthropic's Messages API. Both posts describe at length how the result was checked.

### Did any of them use Rust Anything?

No. What we ported with our own tool is on [a page of its own](/docs/real-world/overview), with the slow results next to the fast ones.

### How do I add a case?

[Open an issue](https://github.com/erkamyaman/rust-anything/issues/new) with a link to a page by the makers. It needs a number or a clear result, good or bad.

Next: [When a rewrite pays off](/docs/migrate/rewrite-in-rust) · [Speedup calculator](/docs/migrate/speedup-calculator) · [What a port costs](/docs/migrate/cost-and-speedup)
