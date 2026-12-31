---
title: "把代码移植到 Rust 时容易出错的 40 处差异"
description: 同一行代码，在 Rust 中得到的结果与 Python、JavaScript、Ruby、PHP、Go、Java 或 C# 不同。40 个例子，全部实际运行过，每一组都附有解决办法。
---

# 把代码移植到 Rust 时容易出错的地方

**移植后的代码能编译，测试全部通过，结果却还是不一样。** 常见原因就是下面这 40 行。我们在 2026 年 12 月 29 日用以下版本逐一运行过：Rust 1.100（`serde_json` 1 和 `regex` 1）、Python 3.13、Node.js 24、Ruby 4.0、PHP 8.5、Go 1.24、Java 21 和 .NET 11。

## 舍入和除法 {#rounding-and-division}

| 运行的内容 | Rust | 其他语言 |
| --- | --- | --- |
| 对 `2.5` 取整 | `3` | Python 和 C# 是 `2` |
| 对 `-2.5` 取整 | `-3` | Python、JavaScript、Java 和 C# 是 `-2` |
| `0.125` 保留两位小数 | `0.12` | JavaScript、Java 和 PHP 的 `number_format` 是 `0.13` |
| `2.5` 不保留小数 | `2` | JavaScript、Java 和 PHP 的 `number_format` 是 `3` |
| `-7` 除以 `2`，整数除法 | `-3` | Python 和 Ruby 是 `-4` |
| `-7` 对 `3` 取余 | `-1` | Python 和 Ruby 是 `2` |

Rust 有两种舍入方式：`round()` 向远离零的方向舍入，`format!("{:.0}")` 则舍入到偶数，所以 `2.5` 可能变成 `3`，也可能变成 `2`。想得到与 Python 和 C# 的 `round` 相同的结果，请用 `round_ties_even()`。想得到与 Python 和 Ruby 除法相同的结果，在除数为正数时请用 `div_euclid` 和 `rem_euclid`。

`1.005` 保留两位小数，Rust 得到 `1.00`，而 Java 的 `String.format`、PHP 和 Ruby 的 `round`、C# 的 `"0.00"` 以及 JavaScript 的 `Intl.NumberFormat` 得到 `1.01`。原因和对应的 Rust 函数见[英文文章](/blog/rounding-to-2-decimals)。

## 数字转成文本

| 运行的内容 | Rust | 其他语言 |
| --- | --- | --- |
| `1e21` | `1000000000000000000000` | Python、JavaScript 和 Go 是 `1e+21`，Java 是 `1.0E21` |
| `0.0000001` | `0.0000001` | JavaScript 是 `1e-7`，Python 和 Go 是 `1e-07` |
| `1.0` | `1` | Python、Ruby 和 Java 是 `1.0` |
| `-0.0` | `-0` | JavaScript 是 `0`，Python、Ruby 和 Java 是 `-0.0` |

`format!("{:?}")` 会输出 `1.0`、`1e21` 和 `1e-7`，更接近 Python 和 JavaScript，但仍不完全相同。

## 非常大的数字

| 运行的内容 | Rust | 其他语言 |
| --- | --- | --- |
| 最大的 64 位整数加 1 | 调试构建中程序中止，发布构建中得到 `-9223372036854775808` | Python 和 Ruby 得到精确结果，JavaScript 是 `9223372036854776000` |
| 把 `1e20` 转成整数 | `9223372036854775807` | Python、Ruby 和 JavaScript 得到精确结果 |

`cargo test` 运行的是调试构建，而用户拿到的是发布构建，所以在第一行里，Rust 自己前后也不一致。`checked_add` 在两种构建中都能发现溢出。

## 文本

| 运行的内容 | Rust | 其他语言 |
| --- | --- | --- |
| `"😀"` 的长度 | `4` | Python 和 Ruby 是 `1`，JavaScript、Java 和 C# 是 `2` |
| `"é"` 的长度 | `2` | Python、Ruby、JavaScript、Java 和 C# 是 `1` |
| 取 `"naïve"` 的前 3 个 | 程序中止，因为第 3 个字节在 `ï` 的中间 | Python、Ruby、JavaScript、Java 和 C# 是 `naï` |
| 取 `"hello"` 的第 1 到 100 个 | 程序中止 | Python、Ruby、JavaScript 和 PHP 是 `ello` |
| `"ß"` 转成大写 | `SS` | Go、C# 和 PHP 的 `strtoupper` 是 `ß` |
| `trim` 遇到不换行空格 | 去掉 | Ruby、PHP 和 Java 会保留 |
| `trim` 遇到字节顺序标记 | 保留 | JavaScript 会去掉 |
| 替换 `"a-b-c"` 中的 `-` | 全部替换 | JavaScript 的 `replace` 只替换第一个 |
| 用 `""` 拆分 `"abc"` | 5 个部分，第一个和最后一个为空 | JavaScript、Ruby、Go 和 Java 是 3 个部分 |

`len()` 计算的是字节数。`chars().count()` 的算法与 Python 和 Ruby 相同，`encode_utf16().count()` 与 JavaScript、Java 和 C# 相同。`s[0..3]` 会让程序中止的地方，`s.get(0..3)` 会返回 `None`。

## 排序

| 运行的内容 | Rust | 其他语言 |
| --- | --- | --- |
| `10, 9, 1` | `1, 9, 10` | JavaScript 是 `1, 10, 9` |
| `b, a, B, A` | `A, B, a, b` | C# 是 `a, A, b, B` |

## 从文本读取数字

| 运行的内容 | Rust | 其他语言 |
| --- | --- | --- |
| `"12abc"` | 错误 | Ruby、PHP 和 JavaScript 的 `parseInt` 是 `12` |
| `" 42 "` | 错误 | Python、JavaScript、Ruby、PHP 和 C# 是 `42` |
| `""` | 错误 | Ruby、PHP 和 JavaScript 的 `Number` 是 `0` |
| `"1_000"` | 错误 | Python 和 Ruby 是 `1000` |

## 正则表达式

| 运行的内容 | Rust | 其他语言 |
| --- | --- | --- |
| `^\d+$` 匹配 `"12\n"` | 不匹配 | Python、Ruby、PHP、Java 和 C# 匹配 |
| `^\d$` 匹配 `"٣"`（阿拉伯数字 3） | 匹配 | JavaScript、Ruby、PHP、Go 和 Java 不匹配 |
| `^\w$` 匹配 `"é"` | 匹配 | JavaScript、Ruby、PHP、Go 和 Java 不匹配 |

只想匹配普通数字，请写 `[0-9]`。如果原程序允许末尾有换行符，请写 `\n?$`。

## JSON

| 运行的内容 | Rust | 其他语言 |
| --- | --- | --- |
| `"é"` | `"é"` | Python 和 PHP 是 `"\u00e9"`，C# 是 `"\u00E9"` |
| `"😀"` | `"😀"` | Python 和 PHP 是 `"\ud83d\ude00"`，C# 是 `"\uD83D\uDE00"` |
| `"<"` | `"<"` | Go 是 `"\u003c"`，C# 是 `"\u003C"` |
| `"/"` | `"/"` | PHP 是 `"\/"` |
| `1.0` | `1.0` | JavaScript、PHP、Go 和 C# 是 `1` |
| `NaN` | `null` | Python 是 `NaN`，Ruby、Go 和 C# 报错 |
| 一个对象 | `{"a":1}` | Python 是 `{"a": 1}`，多一个空格 |
| 读取 `{"b":1,"a":2}` 再写出 | `{"a":2,"b":1}` | Python、JavaScript、Ruby、PHP 和 C# 保持原来的顺序 |

开启 `serde_json` 的 `preserve_order` 功能后，会保持原来的顺序。

## 除以零

| 运行的内容 | Rust | 其他语言 |
| --- | --- | --- |
| `0.0 / 0.0` | `NaN` | Python 和 PHP 报错 |
| `1.0 / 0.0` 转成文本 | `inf` | JavaScript、Ruby 和 Java 是 `Infinity`，Python 和 PHP 报错 |

## 为什么测试仍然全部通过

测试里只有人想到过的输入，往往是 `3`、`7` 和 `"hello"`。而上面这些差异，要遇到小数 .5、负号、带重音的字母、emoji、空文本或末尾的换行符才会出现。

Anthropic 用 Rust 重写的 Messages API [通过了约 98% 的测试](https://www.anthropic.com/research/migrating-api-to-rust)，但在线上流量中只有约四分之一的输入得到一致的结果。原因之一，就是 Python 在 JSON 中写出 emoji 的方式。Anthropic 在这个项目中没有使用 Rust Anything。

## 找出你代码中的差异

不要靠猜，直接问原程序。下面的命令会用生成的输入，以及你的测试发出的每一次调用来运行 Python 代码，保存结果，再与 Rust 版本对比：

```sh
rust-anything bridge . text.py
rust-anything record rust/text-rs --from-tests -- pytest
rust-anything build rust/text-rs
rust-anything diff rust/text-rs
```

[`diff`](/docs/concepts/diff) 会列出结果不同的输入，并在能判断时指出可能的原因，例如舍入、空白字符，或数字变成了文本。如果要迁移整个程序，请[从外部录制它](/docs/migrate/incremental-rewrite)。

## 常见问题 {#questions}

### Rust 的舍入方式和 Python 不同吗？

不同。Python 的 `round(2.5)` 是 `2`，Rust 的 `2.5_f64.round()` 是 `3`。当数字正好在两个整数中间时，Python 取相邻的偶数，Rust 则向远离零的方向取整。`round_ties_even()` 的做法与 Python 相同。

### 为什么在 Rust 中截取字符串会 panic？

切片按字节计算，而 `ï` 这样的字符占两个字节。从字符中间切开，或者超出文本末尾，都会让程序中止。`s.get(0..3)` 会返回 `None`，`s.chars()` 则逐个字符遍历文本。

### `cargo test` 能发现这些差异吗？

只有当测试里有这样的输入，并且期望的结果来自原程序时才能发现。如果期望的结果由编写移植代码的人来写，里面往往有同样的错误。

## Pro 能帮你做什么

本页的所有内容都是免费的。有了 [Rust Anything Pro](/pro#lookup)，你的智能体还可以查询哪个 Rust crate 能替代你正在使用的库，以及它的行为有哪些不同。

下一步：[从 Python 迁移](/docs/migrate/python-to-rust) · [从 TypeScript 迁移](/docs/migrate/typescript-to-rust) · [从 Go 迁移](/docs/migrate/go-to-rust) · [从 Java 迁移](/docs/migrate/java-to-rust) · [用 Rust 重写的程序](/docs/migrate/rewritten-in-rust)
