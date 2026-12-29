---
title: "Ported to Rust by other people: 12 real projects"
description: "Twelve public projects that moved to Rust with Rust Anything, by people who never worked on it: what they ported, what matched and what got faster."
---

# Projects other people ported

**Twelve projects by people who never worked on Rust Anything, each number linked to the place where they wrote it down.** About 140 public repositories by others hold recordings made with the tool. These twelve finished a real piece and said how it went. We read them on 29 December 2026 and did not run them ourselves.

## Programs and servers

| Project and its old language | What they report |
| --- | --- |
| [GroundTruth-MCP](https://github.com/rm-rf-prod/GroundTruth-MCP), library docs for coding agents (TypeScript) | [432 recorded cases are identical](https://github.com/rm-rf-prod/GroundTruth-MCP/blob/9934f08f56004804f3049e813572729ea2706930/README.md#L167). One command got [27x faster](https://github.com/rm-rf-prod/GroundTruth-MCP/blob/9934f08f56004804f3049e813572729ea2706930/README.md#L143), another [1.1x](https://github.com/rm-rf-prod/GroundTruth-MCP/blob/9934f08f56004804f3049e813572729ea2706930/README.md#L150). The npm package now starts the Rust program |
| [Preman](https://github.com/tranphucbol/preman), an API client (TypeScript and Electron) | [741 of 741 recorded commands pass](https://github.com/tranphucbol/preman/blob/f7723a5238091ccb506dd538a9f422b313c4b8d9/docs/migration/MAP.md#L11). Two parts were [slower](https://github.com/tranphucbol/preman/blob/f7723a5238091ccb506dd538a9f422b313c4b8d9/docs/migration/MAP.md#L138) when TypeScript called them one by one, so they waited for the full Rust version |
| [Selfpush](https://github.com/Mehyar-ALS/Selfpush), a server that sends notes and files between your devices (Go) | [477 of 477 cases pass](https://github.com/Mehyar-ALS/Selfpush/blob/51378e40dd76c78ff63e50df83644f1b29d83658/server/DECISIONS.md#L23). In production since 7 December with [less than half the memory](https://github.com/Mehyar-ALS/Selfpush/blob/51378e40dd76c78ff63e50df83644f1b29d83658/server/DECISIONS.md#L42). The Go server is gone, [the recording stayed as its tests](https://github.com/Mehyar-ALS/Selfpush/blob/51378e40dd76c78ff63e50df83644f1b29d83658/server/DECISIONS.md#L44) |
| [winsur](https://github.com/suriya-z/winsur), a Windows bar for coding agents (JavaScript and Electron) | [172 of 172 cases](https://github.com/suriya-z/winsur/blob/38946b1dd37056a5da233e2b5c5a593d812b8b56/rust/HANDOFF.md#L11) for the server part. Idle memory went from [459 to 22 MB](https://github.com/suriya-z/winsur/blob/38946b1dd37056a5da233e2b5c5a593d812b8b56/rust/HANDOFF.md#L27), the start from [0.8 to 0.1 seconds](https://github.com/suriya-z/winsur/blob/38946b1dd37056a5da233e2b5c5a593d812b8b56/rust/HANDOFF.md#L29) |
| [ableton-cli](https://github.com/EEF-SOWA/ableton-cli), remote control for Ableton Live (Python) | [809 of 809 cases](https://github.com/EEF-SOWA/ableton-cli/blob/c4c1a0fdcf10eb775c503306d015aa630c137a35/rust/HANDOFF.md#L28), and it starts in 14 ms instead of 269. Also [tried with the real Ableton Live 12](https://github.com/EEF-SOWA/ableton-cli/blob/c4c1a0fdcf10eb775c503306d015aa630c137a35/rust/HANDOFF.md#L31) |
| [assertledger](https://github.com/hoklims/assertledger), checks that a regression test catches its bug (TypeScript) | [543 of 543 cases](https://github.com/hoklims/assertledger/blob/f7fb9ee6dffd747af94790a98f600f9924561ed1/docs/adr/rust-migration.md#L89). Commands answer [20 to 27x faster](https://github.com/hoklims/assertledger/blob/f7fb9ee6dffd747af94790a98f600f9924561ed1/CHANGELOG.md#L732) |
| [cron-person](https://github.com/alexgorbatchev/cron-person-cli), a crontab for each folder (Go) | [337 of 337 web requests match](https://github.com/alexgorbatchev/cron-person-cli/blob/22f042d6a9d1eb7cb7543f4555c6fc441f945710/rust/HANDOFF.md#L36), and so do the commands, except for 18 approved differences. [1.27x to 9.30x faster](https://github.com/alexgorbatchev/cron-person-cli/blob/22f042d6a9d1eb7cb7543f4555c6fc441f945710/rust/HANDOFF.md#L58) with 1,000 folders |
| [Yin-Panel](https://github.com/yinorg/Yin-Panel), a start page for your own server (Go) | [665 of 665 cases](https://github.com/yinorg/Yin-Panel/blob/d9ac0c391026f7b7622b1db333e4aae1903dc9e2/backend/app-cases/replay-report.md#L5), replayed [on every push](https://github.com/yinorg/Yin-Panel/blob/d9ac0c391026f7b7622b1db333e4aae1903dc9e2/.github/workflows/rust-check.yml#L58). Each request costs [2 to 5x less CPU](https://github.com/yinorg/Yin-Panel/blob/d9ac0c391026f7b7622b1db333e4aae1903dc9e2/docs/engineering/BENCHMARKS.md#L198) |

## Engines and slow steps

| Project and its old language | What they report |
| --- | --- |
| [olaf-rs](https://github.com/CasHil/olaf-rs), recognizes music from a short clip (C) | [Every recording is replayed in CI](https://github.com/CasHil/olaf-rs/blob/eebbd58a9ab7b46ba649877c65c218f6e2e97256/README.md#L157). Indexing 12 minutes of audio takes [214 ms instead of 379](https://github.com/CasHil/olaf-rs/blob/eebbd58a9ab7b46ba649877c65c218f6e2e97256/README.md#L89) on one core, [partly because of compiler settings](https://github.com/CasHil/olaf-rs/blob/eebbd58a9ab7b46ba649877c65c218f6e2e97256/README.md#L107) |
| [KuzuKey](https://github.com/1llum1n4t1s/KuzuKey), a Japanese keyboard for Windows (Swift) | [724 of 724 cases](https://github.com/1llum1n4t1s/KuzuKey/blob/773672b0e25b84919692de7e430fe683d96868f8/engine/rust/MAP.md#L61) for the engine that turns kana into kanji |
| [mitosis-rs](https://github.com/teamgroove/mitosis-rs), one component for many frameworks (TypeScript) | [90 of 90 cases, byte for byte](https://github.com/teamgroove/mitosis-rs/blob/98022c26469324a45da5852e240ff036e53fc0e9/docs/content/GATE.md). One file takes [1.55 ms instead of 1.3 seconds](https://github.com/teamgroove/mitosis-rs/blob/98022c26469324a45da5852e240ff036e53fc0e9/docs/content/BENCHMARK.md#L92), and [88.5% of that was Node starting up](https://github.com/teamgroove/mitosis-rs/blob/98022c26469324a45da5852e240ff036e53fc0e9/docs/content/BENCHMARK.md#L36) |
| [TaxonDBBuilder](https://github.com/NaokiShibata/TaxonDBBuilder), DNA databases for biology (Python) | Only two slow steps moved. One went from [27 to 1.4 seconds](https://github.com/NaokiShibata/TaxonDBBuilder/blob/0494dabf4173a25ab9e66c25c336b4cebc0a9568/CHANGELOG.md#L29) with the same bytes, the other from [10.7 to 4.5](https://github.com/NaokiShibata/TaxonDBBuilder/blob/0494dabf4173a25ab9e66c25c336b4cebc0a9568/CHANGELOG.md#L28) |

## What we learn from them

- **The recording outlives the port.** Selfpush and Yin-Panel keep their cases as the tests of the new program.
- **Small functions stay slow when the old language calls them one by one.** Preman measured 2.5x and 7.9x slower, and turned those parts on only when the whole program had moved.
- **The last step is sometimes manual.** Preman, assertledger, ableton-cli, Yin-Panel and KuzuKey could not use `app lift`, took the old program out by hand and wrote down why. GroundTruth-MCP was stopped by a mistake in our tool and [reported it](https://github.com/erkamyaman/rust-anything/issues/2123). It is fixed.
- **Rust alone is not a speedup.** Olaf was already fast in C. Casper Hildebrand wrote [a good post about that port](https://blog.cashil.dev/posts/olaf-in-rust/): the first version was no faster, the gain came afterwards.

What we ported ourselves is on [the overview page](/docs/real-world/overview). To measure your own code first, start with [`worth-it`](/docs/concepts/worth-it).

## Add yours

Ported something, with a good result or a bad one? [Open an issue](https://github.com/erkamyaman/rust-anything/issues/new) with a link to the numbers. The same way works if you want your project off this page.
