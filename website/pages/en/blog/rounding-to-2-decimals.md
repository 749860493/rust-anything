---
title: "Rounding to 2 decimals: the top answer stops working at $4"
description: "I rounded 10,000 prices in nine languages. In five of them, two normal functions give two answers. And the best-known JavaScript fix does nothing from $4 up."
date: "2026-12-31"
image: /posts/rounding-to-2-decimals.png
---

# Rounding to 2 decimals: the top answer stops working at $4

A coffee for $2.01 at half price costs $1.005. Is that $1.00 or $1.01?

I asked nine languages. Four of them said $1.00. The other five said both, depending on the function I called.

| Language | $1.00 | $1.01 |
| --- | --- | --- |
| JavaScript | `toFixed(2)` | `Intl.NumberFormat` |
| Java | `DecimalFormat("0.00")` | `String.format("%.2f")` |
| PHP | `sprintf("%.2f")` | `round`, `number_format` |
| C# | `ToString("F2")`, `Math.Round` | `ToString("0.00")` |
| Ruby | `format("%.2f")` | `round(2)` |
| Python | `round(x, 2)`, `f"{x:.2f}"` | |
| Go | `Sprintf("%.2f")` | |
| C | `printf("%.2f")` | |
| Rust | `format!("{:.2}")` | |

## Why there are two answers

A float can't hold 1.005. It holds 1.00499999999999989, the closest number it has.

The functions on the left round that number. It's a tiny bit under the middle, so it goes down. The ones on the right round what you see when you print it. There 1.005 is exactly the middle, and it goes up, like on paper.

Both make sense. They just aren't the same.

## How often it matters

I took every price from $0.005 to $99.995 that ends in a 5 at the third place. That's 10,000 prices, and on paper all of them go up.

| Function | A cent too low |
| --- | ---: |
| `%.2f` in C, Go and PHP, `{:.2}` in Rust, `F2` in C#, `round` in Python, `DecimalFormat` in Java | 5,000 |
| `format("%.2f")` in Ruby | 4,999 |
| `toFixed(2)` in JavaScript | 4,800 |
| `Math.round(x * 100) / 100` in JavaScript, with `/ 100.0` in Java | 572 |
| Everything in the $1.01 column | 0 |

The other 90,001 prices with three decimals came out the same everywhere. So a test with $9.99 and $12.50 never finds this. You need a discount, a tax or a price per gram.

## The answer with 5,578 votes

If you look for a fix in JavaScript, you find [this question on Stack Overflow](https://stackoverflow.com/questions/11832914/how-to-round-to-at-most-2-decimal-places). It has almost five million views. The accepted answer says:

```js
Math.round((num + Number.EPSILON) * 100) / 100
```

It gets 1.005 right. But without `Number.EPSILON` 572 of my prices were a cent too low, and with it 557 still are. It fixes 15, and the biggest one is $2.445.

![10,000 prices, one dot each, one dollar per row. The ones that come out a cent too low are white. Math.round(x * 100) / 100 has 572 of them, with Number.EPSILON it's 557, and Intl.NumberFormat has none.](/posts/rounding-to-2-decimals.png)

Every dot is a price, every row is a dollar. The first two pictures look the same because they nearly are.

`Number.EPSILON` is about 0.0000000000000002. Next to a price of $4 or more that's so little that nothing changes:

```js
4.015 + Number.EPSILON === 4.015 // true
```

Refunds are worse. `Math.round` moves halves up, and for a negative number up means toward zero. So -1.005 becomes -1.

`Intl.NumberFormat` got all 10,000 right in Node 24 and Chrome 159, and the same prices with a minus too:

```js
const price = new Intl.NumberFormat('en-US', {
  minimumFractionDigits: 2,
  maximumFractionDigits: 2
})

price.format(4.015) // "4.02"
```

## What I'd do

**Write down the rule.** "Two decimals" isn't one. "Round the printed price, halves go up" is.

**Count money in cents or in a decimal type.** Then half of 2.01 really is 1.005. But look at the default there too. `Math.Round(1.005m, 2)` in C# and `round(Decimal("1.005"), 2)` in Python give 1.00, because they send a half to the even digit. Ruby's `BigDecimal` gives 1.01. Java's `BigDecimal` throws an error until you name the rule. I like that one best.

**Test with 0.125, 1.005, 1.115 and 4.015.** Normal prices don't show the difference, these four do.

## If you move the code to Rust

`{:.2}` rounds like C, Go and Python. If the original used `String.format` in Java, `round` in PHP or Ruby, or `Intl` in JavaScript, half of those prices would be a cent lower in Rust, and nothing would tell you. This gives you the right column:

```rust
use rust_decimal::{Decimal, RoundingStrategy};

fn round_as_printed(price: f64) -> String {
    let printed: Decimal = price.to_string().parse().expect("a normal price");
    let rounded = printed.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero);
    format!("{rounded:.2}")
}
```

I compared it with Java, PHP, Ruby, C# and Node on 108,002 numbers. All equal.

Finding places like this is why I made [Rust Anything](/docs/introduction/quick-start). It gives the old code and the Rust version the same inputs and shows every answer that isn't the same. If you only want to look at one function first, paste it into the [port checker](/docs/migrate/port-checker). It marks lines like these, right in your browser.

I ran all of this with Node 24, Java 21, PHP 8.5, .NET 11, Ruby 4.0, Python 3.15, Go 1.24, Rust 1.100 and Apple's clang.
