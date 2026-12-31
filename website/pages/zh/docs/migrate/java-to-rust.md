---
title: 把 Java 迁移到 Rust
description: 一个 Java 服务迁移到 Rust 能得到什么：同一个服务、同样的请求下的实测数据，途中容易出错的地方，以及什么时候该留在 Java。
---

# 把 Java 迁移到 Rust

**把 Java 服务迁移到 Rust，最好的理由是内存，很少单纯是速度。** JVM 会在运行时把繁忙的代码编译成机器码，所以预热后的 Java 服务已经很快。代价是内存：运行时本身、每个对象的头部，以及留给垃圾回收器的空间。

2026 年 12 月，亚马逊让这个话题受到关注。AWS 的一位高管说，因为内存紧缺，公司正在用 AI 把 Java 软件改写成 Rust。按这位高管给出的数字，仅换语言就能省下 10% 到 30% 的内存，有些服务在进一步调优后最多可省 90%（[Yahoo Finance，转引 The Information](https://finance.yahoo.com/technology/ai/articles/ai-software-rewrites-cut-dram-145234490.html)）。

Google 对自家的构建工具 Bazel 也有类似的计划。团队打算用 Rust 一块一块地替换 Java 代码，并希望在大多命中缓存的构建上省下一半的峰值内存。在迁移完成之前，Java 版本一直作为判断对错的参照（[Bazel issue 32824](https://github.com/bazelbuild/bazel/issues/32824)）。这是 2026 年 11 月的计划，还不是结果。

## 好理由和坏理由

| 理由 | Rust 有望帮上忙吗？ |
| --- | --- |
| 同一个小服务运行很多份，一台机器能放几份取决于内存 | 能。先把堆调小，见下文 |
| 运行时间很短的进程，例如云函数和命令行工具 | 能。Rust 没有需要启动的运行时 |
| 垃圾回收停顿 | 也许。先试试 ZGC |
| 某一个方法很慢 | 通常不能。从 Java 调用 Rust 的开销比大多数方法本身还大 |
| 觉得 Java 过时了 | 不能 |

## 我们的实测数据

我们为本页用 Java 21 写了一个小型商品服务：335 行，不用框架，所有商品都在内存中。Claude Code 把它改写成了 Rust。下面的两个 Rust 版本对录制的全部 536 个请求都给出了与 Java 相同的回答。然后，每个版本都在一台 M4 芯片的 MacBook 上接受同样的流量。

### 内存

| 版本 | 1,000 件商品 | 200,000 件商品 |
| --- | --- | --- |
| Java，默认设置 | 253 MB | 911 MB |
| Java，调小堆 | 105 MB | 234 MB |
| Rust，逐行翻译 | 7 MB | 126 MB |

这些是有流量时的最高值。服务存放的数据越少，它的内存中 JVM 自身所占的部分就越大，Rust 省下的也就越多。小数据量的服务启动也更快：17 ms，而 Java 是 155 ms。

### 速度

| 版本（200,000 件商品） | 每 1,000 个请求的 CPU 时间 | 每秒最多请求数 |
| --- | --- | --- |
| Java，默认设置 | 2.5 s | 2,300 |
| Java，调小堆 | 2.8 s | 700 |
| Rust，逐行翻译 | 2.0 s | 3,700 |
| Java，改进了搜索 | 0.9 s | 32,400 |
| Rust，改进了搜索 | 0.6 s | 40,300 |

- **逐行翻译大约省下五分之一的 CPU 时间。** 只有 1,000 件商品时，Java 每秒能处理的请求甚至比这个翻译版更多：121,000 对 108,000。
- **最大的收获来自一个想法。** 其中一个 AI 改写版在启动时就把所有商品按名称排好序，而原实现每次搜索都要重新给命中的商品排序。我们把同样的想法用在 Java 上，它能处理的请求变成了 14 倍，一行 Rust 都不需要。
- **Rust 让这个想法只占很小的内存。** 改进后的搜索在 Java 中需要 1,053 MB，在 Rust 中需要 123 MB。

每个数字都是三到六次运行的中位数，CPU 时间在每秒 300 个请求时测得。这台 Mac 当时还在做别的工作，所以请忽略细小的差别。

## 先试试更小的堆

不做任何设置时，JVM 的堆最多可以用到机器内存的四分之一，有 200,000 件商品时，我们的服务总共用到了 911 MB。加上 `-XX:+UseSerialGC -Xmx160m` 之后，同一个程序停在 234 MB，在每秒 300 个请求时回答得一样快。代价是上限：每秒 700 个请求，而不是 2,300 个。堆上限为 128 MB 时，垃圾回收几乎停不下来，最慢的 1% 的回答要花两秒。

只有 1,000 件商品时，`-Xmx32m` 就够了，最高速度只降低 9%。

所以，请拿 Rust 与堆大小合适的 Java 服务比较。在这个例子里，这项设置在 911 MB 中省下 677 MB，迁移到 Rust 再省 108 MB。小数据量的服务先省下 148 MB，剩下的 105 MB 中又省下 98 MB。

## AI 智能体能做到吗？

我们把 Java 文件夹交给 Claude Code 四次，没有给它录制结果。

| 模型 | 相同的回答 | 3,000 个随机请求中不同的 | 时间 | 成本 |
| --- | --- | --- | --- | --- |
| Sonnet 5.6 | 536 / 536 | 0 | 3 分钟 | $0.55 |
| Haiku 5.5 | 535 / 536 | 102 | 11 分钟 | $0.63 |
| Opus 5.6 | 536 / 536 | 0 | 11 分钟 | $2.13 |
| Opus 5.6，要求与 Java 完全一致 | 536 / 536 | 0 | 12 分钟 | $3.44 |

在我们的封闭测试文件夹里，Sonnet 无法编译自己的版本，它也如实说明了。它第一次就写对了，但在回放之前没有人能知道这一点。Haiku 的版本只在奇怪的输入上不同，例如商品编号里的阿拉伯数字字符。这是一个没有数据库的小服务。真实的服务需要更多工作。

## 路线 A：整个服务

从这里开始。Java 程序作为独立进程运行，所以没有任何调用需要从 Java 跨到 Rust。

```sh
rust-anything app record . --http --inputs requests.jsonl -- java -jar app.jar
rust-anything app replay .                                     # Java 服务必须 100% 通过
rust-anything app replay . --build ./target/release/app        # Rust 的回答一样吗？
```

`requests.jsonl` 每行存放一个请求，例如 `{"name":"mug","method":"GET","path":"/search?q=mug"}`。录制器还会加入自己的陷阱用例。它通过 `PORT` 变量把端口告诉服务器，也可以在命令里写 `{port}`。录制会真的运行这个服务，所以请使用带测试数据的副本。

一步做不完？`rust-anything app front-door .` 会写出一个把所有请求转发给 Java 的 Rust 程序。之后每次迁移一个路由。步骤见[渐进式重写指南](/docs/migrate/incremental-rewrite)。

## 路线 B：一个包，从 Java 调用

```sh
rust-anything bridge . src/main/java/com/example/pricing
rust-anything record rust/pricing-rs
rust-anything build rust/pricing-rs       # 先移植 src/port.rs 中的函数
rust-anything diff rust/pricing-rs
rust-anything bench rust/pricing-rs
```

单元是一个由 `public static` 方法组成的包，通过 JNI 调用。在 JDK 21 上的测试中，录制的 4,492 个调用全部一致，但单次调用比 Java **更慢**，耗时是它的 5.6 倍。4 核批处理也更慢：Rust 用了 24.7 ms，Java 用了 9.8 ms。只有每次调用都要完成大量工作的方法才适合这条路线。如果 `bench` 说不行，就停下。

## 容易出错的地方

| Java | 最直接的 Rust 写法 |
| --- | --- |
| `String.format("%.2f", 0.125)` 是 `0.13` | `format!("{:.2}", 0.125)` 是 `0.12` |
| `Math.round(-2.5)` 是 `-2` | `(-2.5_f64).round()` 是 `-3` |
| `"a,b,,".split(",")` 有 2 段 | `split(',')` 有 4 段 |
| `"" + 1e7` 是 `1.0E7` | `10000000` |
| `Integer.parseInt("٧")` 是 `7` | 报错 |
| `1.10` 和 `1.1` 作为 `BigDecimal` 不 `equals` | 在 `rust_decimal` 中相等 |
| `HashMap` 每次运行的顺序都一样 | 每次运行的顺序都不同 |
| `Integer.MAX_VALUE + 1` 回绕 | 在调试构建中 panic |
| `For input string: "abc"` 作为错误文本返回给客户端 | 你自己写的文字 |

每一行我们都运行过。更多例子来自八种语言：[40 处差异](/docs/migrate/what-breaks)。

即使从不输出 `HashMap`，它的顺序也可能有影响。我们的月度报表用 `double` 累加价格，总和的最后几位取决于相加的顺序。

## 用正确的语言设置录制

Java 会按机器的语言设置来格式化数字和转换大小写。我们用英语和土耳其语各运行了一次同一个 Java 程序，536 个回答中有 20 个变了。搜索 `MINI` 时，英语设置下找到 12,497 件商品，土耳其语设置下一件也找不到。下面是月度 CSV 报表中的一行：

```text
2024-01,6184,381833179.37,33.5%    # 英语
2024-01,6184,381833179,37,33,5%    # 土耳其语
```

在土耳其语中，`"MINI".toLowerCase()` 是不带点的 `mını`，而小数逗号把四列变成了六列。Rust 版本在每台机器上的回答都一样。所以请用生产服务器的设置来录制，并决定哪个回答才是对的。

## 常见问题 {#questions}

### Rust 比 Java 快吗？

在我们的测试中快一点。逐行翻译的版本处理 1,000 个请求需要 2.0 s 的 CPU 时间，Java 需要 2.5 s。两边都用改进后的搜索时，分别是 0.6 s 和 0.9 s。数据很少时，Java 每秒能处理的请求甚至比翻译版略多。在承诺任何数字之前，请先测量你自己的服务。

### 把 Java 服务迁移到 Rust 能省多少内存？

我们的服务有 1,000 件商品时从 253 MB 降到 7 MB，有 200,000 件商品时从 911 MB 降到 126 MB。只把 Java 的堆调小，分别能降到 105 MB 和 234 MB。JVM 自身占用的内存会完全消失，而存放数据的内存只会变小。

### AI 能把 Java 转换成 Rust 吗？

小型服务可以。我们的四个版本中有三个第一次就对录制的全部 536 个请求给出了与 Java 相同的回答。剩下的是证明，而录制正是为此而做。

### 适用于 Spring Boot 吗？

`app record` 用启动命令启动任何服务器，只看请求和回答，所以路线 A 适用于 Spring Boot：`-- java -jar app.jar --server.port={port}`。我们自己还没有移植过 Spring Boot 应用，我们的数字来自一个不用框架的服务。

### 应该先试试 GraalVM native image 吗？

如果你只在意启动时间或更小的占用，应该先试。这样可以保留你的 Java 代码。我们没有测量过它。

### 支持哪些 Java 版本？

整个服务可以是任何版本。单个包的桥接层需要 JDK 17 或更新版本。

## Pro 能帮你做什么

本页的所有内容都是免费的。[Rust Anything Pro](/pro#lookup) 会为你导入的每个 Java 库查找对应的 Rust crate，并告诉你行为上有哪些不同。它的 [HTTP 服务](/pro#port-web-server)和[数据库访问](/pro#port-database-layer)技能也适用于 Java。它的加速范围要求一种语言至少有 5 个有移植记录的函数，而 Java 目前还没有这么多。对于 Java，它会回答“not enough evidence”（证据不足），而不是靠猜。

下一步：[用 Rust 重写](/docs/migrate/rewrite-in-rust) · [Java 参考](/docs/languages/java) · [检查 HTTP 一致性](/docs/migrate/http-server-parity) · [渐进式重写](/docs/migrate/incremental-rewrite)
