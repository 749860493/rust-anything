# Why is my Rust slow?

249 public questions about Rust that was slower than another language, sorted by cause, and the test programs for [the article](https://rustanything.ai/blog/why-is-my-rust-slow).

`questions.csv` has a link to every question, the language it was compared with, the main reason, other reasons, if somebody confirmed the fix, and how fast Rust was in the end. Claude read the questions. A second Claude sorted 60 of them without seeing the first answers. It named the same main reason for 55 and the same ending for 42, so the last column is a rough one. If a row is wrong, open an issue.

```sh
python3 run.py
```

You need Python 3.11 or newer and Rust. `run.py` writes a log with 500,000 lines, builds everything and stops if two versions give a different answer. Then it measures:

- **One program** in Python and in Rust, and the same Rust program with one mistake at a time: a debug build, copies, `println!`, no buffer, a list instead of a map, and a regular expression built for every line.
- **Eight small pairs**, a slow and a fast way to do the same: printing, a checksum with an old and a new library version, hashing, the letter at a position, a queue, a search that can stop early, mixing two lists and nested ranges. The last two pairs are about equally fast today.

| Option | What it does |
| --- | --- |
| `--runs 5` | Fewer runs |
| `--lines 100000` | A shorter log |
| `--save results.json` | Save the medians |
