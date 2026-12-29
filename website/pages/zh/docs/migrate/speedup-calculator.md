<script>
import SpeedupCalculator from "../../../../components/docs/SpeedupCalculator" with { island: "load" }
</script>

---
title: Rust 加速比计算器
description: 免费计算器：把程序的一部分迁移到 Rust 后，整次运行能快多少，以及任何移植都无法超过的上限。附真实移植的实测加速比。
---

# Rust 加速比计算器

**看看把程序的一部分迁移到 Rust 后，整个程序能快多少，以及任何重写都无法超过的上限。** 计算器在你的浏览器里运行。两个数字只保存在网址里，方便你分享。

<SpeedupCalculator locale="zh" />

## 这两个数字从哪里来

**占比**是指在一次真实运行中，有多少时间花在你打算移植的那部分。免费的 CLI 可以测出来：

```sh
rust-anything worth-it . -- python3 bench.py
```

它会列出最耗时的函数，并给出每个函数的上限。也可以用性能分析器：Python 用 `py-spy`，Node.js 用 `node --cpu-prof`，Go 用 `go tool pprof`。

**这部分能快多少**，要等移植完成才知道，所以请先试一个保守的数字，再试一个乐观的数字。下面这些是实测结果：

| 移植 | 快了多少 | 能学到什么 |
| --- | ---: | --- |
| [Fuse.js](/docs/real-world/fuse-js)，从 Node 调用，单核 | 5.3x | 一次调用做很多工作，所以往返 Rust 的开销几乎可以忽略 |
| [humanize](/docs/real-world/humanize)，10 个函数，Rust 对比 Python | 0.89x 到 4.8x，中位数 2.1x | 即使原来是 Python，短小的文本函数也没有大家想的快那么多 |
| [validator.js](/docs/real-world/validator-js)，21 项检查，Rust 对比 Node | 0.26x 到 362x，中位数 1.6x | 只要有一个极端值，平均数就没有意义 |
| [vercel/ms](/docs/real-world/vercel-ms)，从 Node 调用 | 0.56x | 函数太小，调用本身的开销比实际工作还大 |

## 计算公式

```text
speedup = 1 / ((1 - p) + p / k)
```

`p` 是占运行时间的比例，`k` 是这部分变快的倍数。假如移植版无限快，上限就是 `1 / (1 - p)`。这就是 1967 年提出的[阿姆达尔定律](https://doi.org/10.1145/1465482.1465560)。

举个例子：一个函数占运行时间的 62%，移植后快了 3 倍（3x）。每 100 秒里，其余部分仍然需要 38 秒，这个函数现在需要 20.7 秒，合计 58.7 秒，也就是 1.70x。

## 常见问题 {#questions}

### 计算器没有算进哪些开销？

从其他语言调用 Rust、把数据转换成 Rust 的值再转换回来，以及启动程序的时间。如果这部分是在等数据库、磁盘或网络，换成 Rust 之后等的时间一样长。所以只计算它真正用于计算的时间。

### 为什么函数快了 10 倍，整个程序却没有？

因为程序的其余部分没有变。如果这个函数占了一半的运行时间，另一半仍然在那里，整次运行永远超不过 2x。

### 加速比达到多少，移植才值得？

`worth-it` 默认以整次运行提速 1.3x 为目标。低于这个数字，大多数团队感觉不到差别，却会感觉到项目里多了一种语言。你可以用 `--target` 设定自己的目标。

### 怎么分享结果？

点击“复制这个结果的链接”。地址里包含这两个数字，例如 [62% 和 3x](/docs/migrate/speedup-calculator?share=62&speed=3)。

接下来：[一次移植的成本](/docs/migrate/cost-and-speedup) · [Rust 值不值得？](/docs/concepts/worth-it) · [什么时候值得重写](/docs/migrate/rewrite-in-rust)
