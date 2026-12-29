---
title: "其他人移植到 Rust 的 12 个真实项目"
description: "十二个用 Rust Anything 迁移到 Rust 的公开项目，作者都没有参与过这个工具的开发：他们移植了什么，有多少用例一致，哪些地方变快了。"
---

# 其他人移植的项目

**十二个项目，作者都没有参与过 Rust Anything 的开发，每个数字都链接到他们自己写下它的位置。** 大约有 140 个由其他人维护的公开仓库里保存着用这个工具做的录制。这十二个项目完成了真实的一部分，并写明了结果。我们在 2026 年 12 月 29 日阅读了这些内容，没有自己运行过它们。

## 程序与服务端

| 项目与原来的语言 | 作者报告的结果 |
| --- | --- |
| [GroundTruth-MCP](https://github.com/rm-rf-prod/GroundTruth-MCP)，为编程智能体提供库文档（TypeScript） | [432 条录制用例完全一致](https://github.com/rm-rf-prod/GroundTruth-MCP/blob/9934f08f56004804f3049e813572729ea2706930/README.md#L167)。一条命令[快了 27 倍](https://github.com/rm-rf-prod/GroundTruth-MCP/blob/9934f08f56004804f3049e813572729ea2706930/README.md#L143)，另一条只快了 [1.1 倍](https://github.com/rm-rf-prod/GroundTruth-MCP/blob/9934f08f56004804f3049e813572729ea2706930/README.md#L150)。npm 包现在启动的是 Rust 程序 |
| [Preman](https://github.com/tranphucbol/preman)，API 客户端（TypeScript 与 Electron） | [741/741 条录制命令通过](https://github.com/tranphucbol/preman/blob/f7723a5238091ccb506dd538a9f422b313c4b8d9/docs/migration/MAP.md#L11)。有两个部分由 TypeScript 逐次调用时[更慢](https://github.com/tranphucbol/preman/blob/f7723a5238091ccb506dd538a9f422b313c4b8d9/docs/migration/MAP.md#L138)，所以等到整个程序都换成 Rust 才启用 |
| [Selfpush](https://github.com/Mehyar-ALS/Selfpush)，在你的设备之间传送笔记和文件的服务端（Go） | [477/477 条用例通过](https://github.com/Mehyar-ALS/Selfpush/blob/51378e40dd76c78ff63e50df83644f1b29d83658/server/DECISIONS.md#L23)。12 月 7 日起用于生产环境，[内存不到原来的一半](https://github.com/Mehyar-ALS/Selfpush/blob/51378e40dd76c78ff63e50df83644f1b29d83658/server/DECISIONS.md#L42)。Go 服务端已经移除，[录制的用例留下来作为它的测试](https://github.com/Mehyar-ALS/Selfpush/blob/51378e40dd76c78ff63e50df83644f1b29d83658/server/DECISIONS.md#L44) |
| [winsur](https://github.com/suriya-z/winsur)，Windows 上给编程智能体用的状态栏（JavaScript 与 Electron） | [172/172 条用例](https://github.com/suriya-z/winsur/blob/38946b1dd37056a5da233e2b5c5a593d812b8b56/rust/HANDOFF.md#L11)（服务端部分）。空闲内存从 [459 MB 降到 22 MB](https://github.com/suriya-z/winsur/blob/38946b1dd37056a5da233e2b5c5a593d812b8b56/rust/HANDOFF.md#L27)，启动时间从 [0.8 秒降到 0.1 秒](https://github.com/suriya-z/winsur/blob/38946b1dd37056a5da233e2b5c5a593d812b8b56/rust/HANDOFF.md#L29) |
| [ableton-cli](https://github.com/EEF-SOWA/ableton-cli)，遥控 Ableton Live（Python） | [809/809 条用例](https://github.com/EEF-SOWA/ableton-cli/blob/c4c1a0fdcf10eb775c503306d015aa630c137a35/rust/HANDOFF.md#L28)，启动只要 14 毫秒，原来是 269 毫秒。还[在真实的 Ableton Live 12 上试过](https://github.com/EEF-SOWA/ableton-cli/blob/c4c1a0fdcf10eb775c503306d015aa630c137a35/rust/HANDOFF.md#L31) |
| [assertledger](https://github.com/hoklims/assertledger)，检查回归测试是否真的能抓到它要防的 bug（TypeScript） | [543/543 条用例](https://github.com/hoklims/assertledger/blob/f7fb9ee6dffd747af94790a98f600f9924561ed1/docs/adr/rust-migration.md#L89)。命令的响应[快 20 到 27 倍](https://github.com/hoklims/assertledger/blob/f7fb9ee6dffd747af94790a98f600f9924561ed1/CHANGELOG.md#L732) |
| [cron-person](https://github.com/alexgorbatchev/cron-person-cli)，每个文件夹一份 crontab（Go） | [337/337 条网页请求一致](https://github.com/alexgorbatchev/cron-person-cli/blob/22f042d6a9d1eb7cb7543f4555c6fc441f945710/rust/HANDOFF.md#L36)，命令也一致，只有 18 处经过批准的差异。在 1,000 个文件夹时[快 1.27 到 9.30 倍](https://github.com/alexgorbatchev/cron-person-cli/blob/22f042d6a9d1eb7cb7543f4555c6fc441f945710/rust/HANDOFF.md#L58) |
| [Yin-Panel](https://github.com/yinorg/Yin-Panel)，自己服务器上的起始页（Go） | [665/665 条用例](https://github.com/yinorg/Yin-Panel/blob/d9ac0c391026f7b7622b1db333e4aae1903dc9e2/backend/app-cases/replay-report.md#L5)，[每次推送都会回放](https://github.com/yinorg/Yin-Panel/blob/d9ac0c391026f7b7622b1db333e4aae1903dc9e2/.github/workflows/rust-check.yml#L58)。每个请求消耗的 CPU 是原来的[二分之一到五分之一](https://github.com/yinorg/Yin-Panel/blob/d9ac0c391026f7b7622b1db333e4aae1903dc9e2/docs/engineering/BENCHMARKS.md#L198) |

## 引擎与耗时步骤

| 项目与原来的语言 | 作者报告的结果 |
| --- | --- |
| [olaf-rs](https://github.com/CasHil/olaf-rs)，从一小段声音认出音乐（C） | [CI 会回放每一份录制](https://github.com/CasHil/olaf-rs/blob/eebbd58a9ab7b46ba649877c65c218f6e2e97256/README.md#L157)。为 12 分钟的音频建索引，单核只要 [214 毫秒，原来是 379 毫秒](https://github.com/CasHil/olaf-rs/blob/eebbd58a9ab7b46ba649877c65c218f6e2e97256/README.md#L89)，[其中一部分来自编译器设置](https://github.com/CasHil/olaf-rs/blob/eebbd58a9ab7b46ba649877c65c218f6e2e97256/README.md#L107) |
| [KuzuKey](https://github.com/1llum1n4t1s/KuzuKey)，Windows 上的日语输入法（Swift） | [724/724 条用例](https://github.com/1llum1n4t1s/KuzuKey/blob/773672b0e25b84919692de7e430fe683d96868f8/engine/rust/MAP.md#L61)，移植的是把假名转换成汉字的引擎 |
| [mitosis-rs](https://github.com/teamgroove/mitosis-rs)，一个组件用于多个框架（TypeScript） | [90/90 条用例逐字节一致](https://github.com/teamgroove/mitosis-rs/blob/98022c26469324a45da5852e240ff036e53fc0e9/docs/content/GATE.md)。处理一个文件只要 [1.55 毫秒，原来是 1.3 秒](https://github.com/teamgroove/mitosis-rs/blob/98022c26469324a45da5852e240ff036e53fc0e9/docs/content/BENCHMARK.md#L92)，而[其中 88.5% 是 Node 的启动时间](https://github.com/teamgroove/mitosis-rs/blob/98022c26469324a45da5852e240ff036e53fc0e9/docs/content/BENCHMARK.md#L36) |
| [TaxonDBBuilder](https://github.com/NaokiShibata/TaxonDBBuilder)，生物学用的 DNA 数据库（Python） | 只移植了两个耗时步骤。一个从 [27 秒降到 1.4 秒](https://github.com/NaokiShibata/TaxonDBBuilder/blob/0494dabf4173a25ab9e66c25c336b4cebc0a9568/CHANGELOG.md#L29)，输出逐字节一致；另一个从 [10.7 秒降到 4.5 秒](https://github.com/NaokiShibata/TaxonDBBuilder/blob/0494dabf4173a25ab9e66c25c336b4cebc0a9568/CHANGELOG.md#L28) |

## 我们从中学到什么

- **录制的寿命比移植过程更长。** Selfpush 和 Yin-Panel 把用例保留下来，作为新程序的测试。
- **小函数由原来的语言逐次调用时仍然很慢。** Preman 测得慢 2.5 倍和 7.9 倍。等整个程序都迁移之后，这些部分才真正启用。
- **最后一步有时要手工完成。** Preman、assertledger、ableton-cli、Yin-Panel 和 KuzuKey 无法使用 `app lift`，于是手工移除了原来的程序，并写明了原因。GroundTruth-MCP 被我们工具里的一个错误挡住，并[报告了它](https://github.com/erkamyaman/rust-anything/issues/2123)。这个错误已经修复。
- **换成 Rust 本身并不会变快。** Olaf 的 C 版本本来就很快。Casper Hildebrand 写了[一篇很好的文章](https://blog.cashil.dev/posts/olaf-in-rust/)讲这次移植：第一个版本并没有更快，提速是后来才有的。

我们自己做的移植在[概览页](/docs/real-world/overview)。想先测量自己的代码，从 [`worth-it`](/docs/concepts/worth-it) 开始。

## 加上你的项目

移植过什么，结果好或不好都可以？[提一个 issue](https://github.com/erkamyaman/rust-anything/issues/new)，附上数字的链接。如果你想把自己的项目从这一页移除，也用同样的方式。
