<script>
import SpeedupCalculator from "../../../../components/docs/SpeedupCalculator" with { island: "load" }
</script>

---
title: Rust speedup calculator
description: "Free calculator: how much faster your whole program gets when one part moves to Rust, and the limit no port can beat. With speedups measured in real ports."
---

# Rust speedup calculator

**See what the whole program gains when one part of it moves to Rust, and the limit no rewrite can beat.** The calculator runs in your browser. Your two numbers are only kept in the address, so you can share them.

<SpeedupCalculator locale="en" />

## Where the numbers come from

**The share** is how much of a real run is spent in the part you want to port. The free CLI measures it:

```sh
rust-anything worth-it . -- python3 bench.py
```

It lists the functions that take the most time, each with its own limit. A profiler works too: `py-spy` for Python, `node --cpu-prof` for Node.js, `go tool pprof` for Go.

**The speedup of the part** is only known after the port, so try a careful number and a hopeful one. These were measured:

| Port | How much faster | What to learn from it |
| --- | ---: | --- |
| [Fuse.js](/docs/real-world/fuse-js), called from Node on one core | 5.3x | One call does a lot of work, so the way to Rust and back hardly counts |
| [humanize](/docs/real-world/humanize), 10 functions, Rust against Python | 0.89x to 4.8x, middle 2.1x | Even in Python, short text functions gain less than people expect |
| [validator.js](/docs/real-world/validator-js), 21 checks, Rust against Node | 0.26x to 362x, middle 1.6x | One extreme value makes any average useless |
| [vercel/ms](/docs/real-world/vercel-ms), called from Node | 0.56x | The function is so small that the call costs more than the work |

## The formula

```text
speedup = 1 / ((1 - p) + p / k)
```

`p` is the share of the run and `k` is how much faster that part gets. With an infinitely fast port, the limit is `1 / (1 - p)`. This is [Amdahl's law](https://doi.org/10.1145/1465482.1465560) from 1967.

An example: a function takes 62% of the run and gets 3x faster. The rest still takes 38 of every 100 seconds, and the function now takes 20.7. That makes 58.7 seconds, or 1.70x.

## Questions

### What does the calculator leave out?

Calling Rust from another language, turning the data into Rust values and back, and starting the program. If the part waits for a database, a disk or the network, it waits just as long in Rust. Count only the time it spends computing.

### Why is my program not 10x faster when the function is?

Because the rest of the program did not change. If the function was half of the run, the other half is still there, and the whole run can never get past 2x.

### What speedup makes a port worth it?

`worth-it` uses 1.3x for the whole run as its default target. Below that, most teams will not notice the difference, but they will notice a second language in the project. Set your own target with `--target`.

### How do I share a result?

Use "Copy link to this result". The address holds both numbers, for example [62% and 3x](/docs/migrate/speedup-calculator?share=62&speed=3).

Next: [What a port costs](/docs/migrate/cost-and-speedup) · [What an AI rewrite costs](/docs/migrate/ai-rewrite-cost) · [Is Rust worth it?](/docs/concepts/worth-it) · [When a rewrite pays off](/docs/migrate/rewrite-in-rust)
