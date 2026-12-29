---
title: "用 Rust 重写的程序：21 个案例和实际数据"
description: 哪些应用和服务用 Rust 重写了，作者测到了什么，花了多长时间，还有四个走了另一条路的案例。每个案例都附有来源链接。
---

# 用 Rust 重写的程序

**十七个迁移到 Rust 的程序，以及四个离开 Rust、放弃 Rust 或选择了其他语言的案例。** 每一行都是作者自己公布的结果，并附有链接。这些项目都没有使用 Rust Anything（[这十二个项目用了](/docs/real-world/by-others)）。核对日期：2026 年 12 月 28 日。

## 服务端和云服务

| 程序 | 原来 | 结果 |
| --- | --- | --- |
| [Messages API](https://www.anthropic.com/research/migrating-api-to-rust)，Anthropic，2026 年 | Python | 每个请求的 CPU 用量减少约 70%，开始返回答案的时间缩短约 20%。核心部分的第一版大约用了一周，与线上流量对齐则花了几个月 |
| [FL2 代理](https://blog.cloudflare.com/20-percent-internet-upgrade/)，Cloudflare，2025 年 | NGINX（C）和 Lua | CPU 用量不到原来的一半，网站响应时间的中位数快了 10 毫秒。参与的工程师超过 100 人 |
| [Pingora](https://blog.cloudflare.com/how-we-built-pingora-the-proxy-that-connects-cloudflare-to-the-internet/)，Cloudflare 的另一个代理，2022 年 | NGINX（C）和 Lua | 流量相同的情况下，CPU 用量减少约 70%，内存用量减少 67% |
| [功能开关服务](https://posthog.com/blog/even-faster-more-reliable-flags)，PostHog，2025 年 | Python（Django） | 同样的流量，每月费用从约 8,800 美元降到约 2,800 美元。100 个响应中有 99 个在 85 毫秒内返回，之前是 904 毫秒 |
| [Counter Service](https://engineering.grab.com/counter-service-how-we-rewrote-it-in-rust)，Grab，2025 年 | Go | 同样的流量只需 4.5 个 CPU 核心，原来是 20 个，但最慢的那部分响应并没有变快 |
| [Figma 的文档服务端](https://www.figma.com/blog/rust-in-production-at-figma/)，2018 年 | TypeScript | 把文档转换成字节的过程快了 10 倍以上。只迁移了这一部分，重写整个服务端的计划被放弃了 |
| [Adjudicator](https://www.allthingsdistributed.com/2025/05/just-make-it-scale-an-aurora-dsql-story.html)，Amazon Aurora DSQL 的一部分，2025 年 | Kotlin | 几周后就达到每秒 30,000 个事务。Kotlin 版本调优多年，才做到 3,000 个 |

## 开发者工具

| 程序 | 原来 | 结果 |
| --- | --- | --- |
| [Bun](https://bun.com/blog/bun-in-rust)，隶属 Anthropic，2026 年 | Zig，535,496 行 | 快了 2% 到 5%，128 个旧 bug 不再出现。AI 智能体用 11 天完成移植，花费约 165,000 美元。移植带来 19 个新 bug，后来都已修复 |
| [Vite 8](https://vite.dev/blog/announcing-vite8)，2026 年 | Rollup（TypeScript）和 esbuild（Go） | 新的打包器比 Rollup 快 10 到 30 倍，与 esbuild 差不多快。有一家公司的构建时间从 46 秒降到 6 秒 |
| [fish shell](https://fishshell.com/blog/rustport/)，2024 年 | C++，57,000 行 | 通常略快一些。原计划半年，实际用了将近两年 |
| [静态分析器](https://www.datadoghq.com/blog/engineering/how-we-migrated-our-static-analyzer-from-java-to-rust/)，Datadog，2024 年 | Java | 速度是原来的三倍，内存用量是原来的十分之一。原计划三个月，实际一个月就完成了迁移 |

## 操作系统、浏览器和应用

| 程序 | 原来 | 结果 |
| --- | --- | --- |
| [Binder](https://github.com/torvalds/linux/commit/fd2bc059ed466bdd95347a4f7891d150d94e7de2)，Linux 和 Android，2026 年 | C | 在[最初的测试](https://lkml.iu.edu/hypermail/linux/kernel/2311.0/00612.html)中，代码量和速度都与原来差不多。Linux 7.4 移除了 C 版本 |
| [`ls`、`cp` 等基本命令](https://discourse.ubuntu.com/t/an-update-on-rust-coreutils/80773)，Ubuntu，2025 和 2026 年 | C | 从 25.10 起默认使用 Rust 版本。安全检查发现了 113 个问题，因此 `cp`、`mv` 和 `rm` 直到 [26.10 才切换](https://documentation.ubuntu.com/release-notes/26.10/) |
| [Stylo](https://hacks.mozilla.org/2019/02/rewriting-a-browser-component-in-rust/)，Firefox，2017 年 | C++，约 160,000 行 | [约 85,000 行](https://blog.rust-lang.org/2017/11/14/Fearless-Concurrency-In-Firefox-Quantum/)。这部分历史上的 69 个安全 bug 中，有 51 个在 Rust 中不可能出现，但重写也让一个旧 bug 重新出现 |
| [wamedia](https://engineering.fb.com/2026/01/27/security/rust-at-scale-security-whatsapp/)，WhatsApp，2026 年 | C++，160,000 行 | 90,000 行，含测试。Meta 表示速度更快、内存用量更少，但没有给出数字 |
| [同步引擎](https://dropbox.tech/infrastructure/rewriting-the-heart-of-our-sync-engine)，Dropbox，2020 年 | Python | 用了四年。Dropbox 说这对他们是个好主意，但在很多其他地方会是个糟糕的主意 |
| [GotaTun](https://mullvad.net/en/blog/announcing-gotatun-the-future-of-wireguard-at-mullvad-vpn)，Mullvad VPN，2025 年 | Go | 在 Android 上，用户能察觉到的崩溃率在最初几周内从 0.40% 降到 0.01% |

## 走了另一条路的项目

| 程序 | 原来 | 发生了什么 |
| --- | --- | --- |
| [curl 的 hyper 后端](https://daniel.haxx.se/blog/2024/12/21/dropping-hyper/)，2024 年 | 可选的 HTTP 部分，用 Rust 编写 | 四年后被移除。当时已完成约 95%，但没有用户想要它，也几乎没有开发者能参与开发 |
| [Prisma](https://www.prisma.io/blog/from-rust-to-typescript-a-new-chapter-for-prisma-orm)，2025 年 | 用 Rust 编写的查询引擎 | 改用 TypeScript。读取 25,000 条记录的时间从 185 毫秒降到 55 毫秒，因为数据不必再在两种语言之间来回转换 |
| [TypeScript 7](https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/)，2026 年 | TypeScript | 微软为它[选择了 Go](https://github.com/microsoft/typescript-go/discussions/411)。完整构建通常快 8 到 12 倍 |
| [Architect of Ruin](https://deadmoney.gg/news/articles/migrating-away-from-rust)，一款游戏，2025 年 | Rust 和 Bevy | 用大约六周改写成 C# 和 Unity。原因是尝试新想法太慢，引擎更新又不断破坏已有功能 |

## 从这份列表能学到什么

- **最常见的收获是 CPU 和内存用量下降。** 响应更快并没有保证。Grab 省下了四分之三的核心，但响应没有变快。
- **功劳不只属于语言。** Cloudflare 说，最大的原因是新系统做的工作更少。PostHog 也减少了数据库的工作。
- **校验比编写花的时间更长。** Anthropic 的版本通过了约 98% 的测试，但在线上流量中只有约四分之一的输入得到一致的结果。[这 40 行代码](/docs/migrate/what-breaks)说明了为什么会这样。完整重写花的时间也比计划更长：fish 原以为需要半年，实际用了将近两年。
- **跨越两种语言之间的边界需要时间。** Anthropic、Cloudflare 和 Prisma 都写到了这一点。我们移植的小型 [`ms` 库](/docs/real-world/vercel-ms)比原实现更慢，也是这个原因。
- **速度不是唯一的理由。** WhatsApp 是为了安全，Mullvad 是为了减少崩溃。

## 轮到你的项目之前

先测量。下面的命令会运行一次你的程序，告诉你哪一部分值得迁移，答案也可能是“keep the original”（保留原实现）：

```sh
npm install -g rust-anything
rust-anything worth-it . -- python3 bench.py
```

把结果填进[加速比计算器](/docs/migrate/speedup-calculator)，看看整个程序能快多少。如果结果依然不错，就[一次迁移一块](/docs/migrate/rewrite-in-rust)，每一块都与旧代码对照。

## 常见问题 {#questions}

### 用 Rust 重写之后，程序一定会更快吗？

不一定。Grab 的服务没有变快，Bun 原本用 Zig 编写，已经很快，所以只快了 2% 到 5%。大幅提升大多来自 Python、Java、Kotlin 和 TypeScript。

### 有人从 Rust 退回来吗？

有。Prisma 把查询引擎改成了 TypeScript，Architect of Ruin 的作者改用 C#，curl 移除了可选的 Rust 部分。

### 其中有 AI 完成的重写吗？

至少有两个。AI 智能体编写了 Bun 的 Rust 版本，也编写了 Anthropic Messages API 的第一版。两篇文章都详细介绍了如何校验结果。

### 这些项目用过 Rust Anything 吗？

没有。我们用自己的工具完成的移植在[单独的页面](/docs/real-world/overview)上，慢的结果和快的结果都列在一起。

### 怎样补充一个案例？

[提一个 issue](https://github.com/erkamyaman/rust-anything/issues/new)，附上作者自己发布的页面链接。页面里要有数字或明确的结果，好坏都可以。

接下来：[什么时候值得重写](/docs/migrate/rewrite-in-rust) · [加速比计算器](/docs/migrate/speedup-calculator) · [移植的成本](/docs/migrate/cost-and-speedup)
