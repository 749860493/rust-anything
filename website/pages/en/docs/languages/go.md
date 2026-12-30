---
title: Port Go to Rust
description: Port a Go package to Rust through typed cgo calls and a generated binary wire, in a package with the original API.
---

# Go

| | |
| --- | --- |
| Unit | a package |
| Bridge | typed cgo calls and a generated binary wire, in a package with the original API |
| Recorded and replayed by | a generated Go driver, built as its own module |
| Needs | Go 1.22+ |
| Status | Verified on `path` from Go 1.24: 2,642/2,642 (542 from Go's own test tables), gate passes |

`profile` works through `go test`: `rust-anything profile <repo> -- go test -run X -bench . ./pkg`. `rust-anything record <crate> --from-tests -- go test ./pkg` adds the calls your tests make. Batches are `NewFnBatch(items)`; close them when done.

## Types with methods

A struct behind a pointer, such as `NewStore(limit int) (*Store, error)` with `Put` and `Count`, is ported as a whole: a Rust struct with `new` and the same methods, which keeps the state. The Go wrapper has the same type, constructor and methods, and it frees the Rust value when Go drops it. `record` makes values and calls their methods in a random order, and `--inputs` takes your own sequences of calls. `--from-tests` adds calls to functions only.

A type stays in Go when callers can reach its fields, when its constructor or one of its methods cannot cross (a callback, a channel, a context, another pointer), or when a method waits for another goroutine. `bridge` names the reason. A function that reads the environment stays too: export one that takes the values as parameters. The rules and the limits are in [types](https://github.com/erkamyaman/rust-anything/blob/main/docs/types.md#structs-with-methods).

## What a port has to get right

- Functions with an anonymous struct parameter or result stay in Go. To bridge one, declare an exported struct with supported fields in the same file and use its name in the signature.
- `path.Clean`: Go's `lazybuf` reads the byte at the write index after it moves back, not the last kept byte (9 cases, from Go's own test table).
- `strings.ToLower` lowers each rune alone: `ΣΊΣΥΦΟΣ` becomes `σίσυφοσ`, where Rust's `to_lowercase` applies the final-sigma rule. Go also maps `İ` to `i`, where Rust gives `i̇`.
- Go slices strings by bytes; a cut through a rune reaches JSON as one U+FFFD per byte.

## Speed

Go runs leaf functions in a few nanoseconds, and one cgo call alone costs about 80 ns. On `path`, `bench` measured the port at about 25x slower per call: port bigger units. As a batch, the work moves to Rust on all cores: `Slugify` over 50,000 strings took 49 ms in Go, and the per-call port ran at 1.1x slower. An earlier 4x batch figure was withdrawn and has not been re-measured. Batch crates allocate with mimalloc: with the system allocator the Go batch was slower than one thread.

Details: [Six languages](/docs/real-world/six-languages).

Should you port Go at all? [Go to Rust migration](/docs/migrate/go-to-rust).
