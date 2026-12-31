# Rust vs Python

The same small programs in both languages. The results are on [rustanything.ai](https://rustanything.ai/docs/compare/rust-vs-python).

```sh
python3 run.py
```

You need Python 3.11 or newer, Rust and 1.6 GB of free disk space for the test data. The script writes the data to `data/`, builds the Rust programs and compares the complete output of each pair. It stops if one byte differs. Then it runs every program 15 times, Python and Rust in turn, and prints the medians.

| Option | What it does |
| --- | --- |
| `--runs 5` | Fewer runs |
| `--only typos,route` | Only these programs |
| `--python python3.15` | Another Python |
| `--data FOLDER` | Keep the test data somewhere else |
| `--save results.json` | Save the medians |

Both versions take the same steps, in plain code. If you know a fairer way to write one of them, open an issue.
