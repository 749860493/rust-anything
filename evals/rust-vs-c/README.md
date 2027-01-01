# Rust vs C and C++

Nine small programs in all three languages, and twelve classic mistakes. The results are on [rustanything.ai](https://rustanything.ai/docs/compare/rust-vs-c).

```sh
python3 run.py
python3 mistakes.py
```

You need Python 3.11 or newer, a C and a C++ compiler, and Rust. macOS and Linux only.

`run.py` uses the test data of [the Python page](../rust-vs-python) and writes it first if it is missing (1.6 GB). It builds every program, compares the complete output and stops if one byte differs. Then it runs every program 15 times, the three languages in turn, and prints the medians.

| Option | What it does |
| --- | --- |
| `--runs 5` | Fewer runs |
| `--only typos,route` | Only these programs |
| `--data FOLDER` | Keep the test data somewhere else |
| `--save results.json` | Save the medians |

`mistakes.py` builds each mistake in C, in C with the sanitizers, in C++ and in Rust, and prints what the compiler said and what the program did. `--only too_big` shows one. C leaves the result of most of these mistakes open, so another compiler or chip can print something else.

`CC` and `CXX` choose other compilers. All three versions take the same steps, in plain code. If you know a fairer way to write one of them, open an issue.
