# Types

`bridge` reads each exported function's types from the source and writes the port's signature in
`port.rs` from them. This page lists, per language, what a source type becomes there, and which
types keep a function in its language, with the reason `bridge` gives.

How to read the tables:

- **Port type** is the Rust type of a parameter or result. A port function returns
  `Result<T, String>` and the table gives the `T`; in C it returns `T`, as the C function does.
- `serde_json::Value` means the value crosses as JSON as it is: objects, maps, unions of different
  types and anything the mapping does not know. One exception: an object with a single key the
  wire reserves as a marker (`$bigint`, `$date`, `$num`, `$bytes`, `$error`, `$undefined`, ...)
  comes back as the value it names, because a port must be able to return a `bigint`, a `Date` or
  `-0`. When such an object is data, write it as `{"$object": ...}`, the escape the wire already
  reserves.
- **refused** means the function stays in its language. The note is the reason `bridge` prints,
  where it names the type.
- A parameter with a default becomes `Option<T>`, unless the default is a literal Rust can write
  (a number, `true`/`false` or a plain string), in Python, Ruby, PHP and C#. In TypeScript and
  JavaScript every parameter with a default is `Option<T>`. PowerShell has its own rule, under
  [PowerShell](#powershell).
- `cargo test --test types_doc` checks every row against the mapping, so a row that no longer
  matches the code fails the build.

## TypeScript

Types are read from the annotations. Local type aliases are resolved first.

| Source type | Port type | Notes |
|---|---|---|
| `string` | `String` | |
| `number` | `f64` | |
| `boolean` | `bool` | |
| `void`, `undefined` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `string[]`, `Array<string>`, `readonly string[]` | `Vec<String>` | |
| `string \| undefined`, `string \| null` | `Option<String>` | |
| `'a' \| 'b'` | `String` | a union of string literals |
| `Promise<boolean>` | `bool` | the port function is `async` |
| `Record<string, number>`, `Map<string, number>`, `{ x: number }` | `serde_json::Value` | |
| `string \| number` | `serde_json::Value` | |
| `(x: number) => number`, `Function` | refused | takes or returns a function |
| `RegExp` | `crate::js::RegExp` | its `source` and `flags`, below |
| `Iterator<number>`, `Generator<number>` | refused | a lazy iterator |

A parameter with no annotation takes its JSDoc type, else the type of its default, else
`serde_json::Value`. A function with a rest parameter (`...xs: string[]`) is kept in TypeScript/JavaScript. A type whose members include a method, and a function's own type parameter
that is not limited to data, are refused too.

## JavaScript

Types are read from JSDoc `@param {T}` and `@returns {T}` tags, or from a `.d.ts` file next to the
source.

When a TypeScript or JavaScript class method returns a promise, `shadow` returns
that same promise to the caller. It calls the port immediately so consecutive
calls reach both instances in the same order. Once both results settle, it
compares the values or errors. This also covers methods written without `async`.
To compare errors, the shadow attaches a rejection handler to the original
promise. If the caller ignores that promise, Node treats the rejection as
handled and skips the `unhandledRejection` event. Callers that use `await`
or `.catch()` still receive the original error. If the shadow cannot encode
a rejection, it reports a mismatch and leaves the caller's promise alone.

Calling a custom `then` method can start a lazy operation. To avoid running
it twice, the shadow uses the built-in `Promise.prototype.then` for promises
and compares other thenables as synchronous values. If a promise subclass
prevents the shadow from attaching a handler, the caller still gets the
original promise and the shadow skips that comparison.

For local classes, `analyze` and `bridge` follow named export lists such as
`class Counter { ... } export { Counter as Tally }`. They read JSDoc on constructors
and instance methods. An assignment such as `this.count = 0` in a JavaScript
constructor exposes a field that a methods-only binding would lose. The plan
reports the blocker when the unit has no bridgeable exports. To compare the
math inside a class like `Vector3`, expose a function that takes component
values and returns plain data, then check the class separately with its callers.

When a TypeScript or JavaScript constructor throws in shadow mode, the caller
receives the original exception. For example, if `new Counter(-1)` throws a
`RangeError` but the port accepts the input or throws a `TypeError`, the shadow
reports a `Counter constructor` mismatch. With `record --messages`, a different
error message also counts. Constructor mismatches stay out of the journal.

| Source type | Port type | Notes |
|---|---|---|
| `{string}`, `{String}` | `String` | |
| `{number}`, `{Number}` | `f64` | |
| `{boolean}` | `bool` | |
| `{string[]}`, `{Array<string>}`, `{Array.<string>}` | `Vec<String>` | |
| `{?number}` | `Option<f64>` | |
| `{number=}` | `Option<f64>` | an optional parameter |
| `{...string}` | refused | takes a rest parameter |
| `{Object.<string, number>}`, `{Object}`, `{*}` | `serde_json::Value` | |
| `{function(string): number}` | `serde_json::Value` | not read: the parameter counts as untyped |
| `{RegExp}` | `crate::js::RegExp` | its `source` and `flags`, below |

### Sparse arrays

For TypeScript and JavaScript, recordings and the JSON path of `index.cjs` read each array
index. In `[, null]`, the first value is `undefined` and the second is `null`. The recording
stores `[{"$undefined":true},null]`. Decoding creates an explicit `undefined` entry, so
`0 in array` cannot distinguish the original hole from an explicit `undefined` after a round trip.
Record again if an older recording saved holes as `null`.

### RegExp

A `RegExp` crosses as data, not as a compiled pattern: `crate::js::RegExp` in the crate's `js.rs`
is a plain struct of `source: String` and `flags: String` (`/a+/gi` is `source: "a+"`,
`flags: "gi"`), which the port compiles with the regex engine it chooses. Both ways it travels as
the marker `{"$regexp": {"source": "a+", "flags": "gi"}}`: in recordings (`cases.jsonl`), on the
JSON path of `index.cjs` and on the binary wire (as JSON text, tag 8), and `index.cjs` makes a
`new RegExp(source, flags)` of a result. A `RegExp` inside a structured value reaches a port that
takes `serde_json::Value` as that marker; `js::RegExp::from_value` reads it and `to_value` writes
one. `lastIndex` and other own properties do not cross.

When a port changes an argument in place, `index.cjs` compares a nested `RegExp` with the old
value at the same property, array index or `Map` key. If the source and flags match, it keeps
the caller's instance and its `lastIndex`. Otherwise it uses the decoded pattern.

A string key still matches after decoding. An object key becomes a new object, so the wrapper
cannot find the old value by that key. Even an unchanged `RegExp` under it starts with
`lastIndex` set to zero.

A port that takes the user's pattern must
reproduce the original's engine on it (V8's syntax, its errors and its matching): `bridge` says so
for each such parameter, and a [domain](../skills/rust-anything/languages/typescript.md#declare-the-domain)
narrows what `record`, `fuzz` and `gate` draw for it.

### Byte arrays

In a structured argument, a `Uint8Array` crosses as `{"$bytes": [1, 2]}` and a Node.js
`Buffer` as `{"$buffer": [1, 2]}`. At the same property, array index or matching `Map`
key, `index.cjs` copies bytes into the old array when its kind and length stay the same.
When a port switches between `Uint8Array` and `Buffer`, the wrapper replaces that value
and leaves the old array untouched.

`record` and `diff` read the indexed elements of a typed array, including a `Buffer`.
For a subarray, only the elements in that view count. A custom `Symbol.iterator` does
not change the recorded values or the bytes `index.cjs` sends in a structured argument.

## Python

Types are read from the hints. `typing.` and quotes around a forward reference are dropped.

| Source type | Port type | Notes |
|---|---|---|
| `str`, `Text`, `typing.Text` | `String` | `Text` when imported from `typing`; a local class named `Text` keeps its own type |
| `int` | `i64` | |
| `float` | `f64` | |
| `bool` | `bool` | |
| `bytes`, `bytearray`, `memoryview` | `Vec<u8>` | |
| `Path`, `pathlib.Path`, `PurePath`, `os.PathLike` | `std::path::PathBuf` | the port gets the path's text (`os.fspath`); a result goes back as a `pathlib.Path` |
| `Optional[Path]`, `Path \| None` | `Option<std::path::PathBuf>` | |
| `None` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `list[str]`, `List[str]`, `Sequence[str]`, `Iterable[str]` | `Vec<String>` | |
| `list` | `Vec<serde_json::Value>` | |
| `Optional[int]`, `int \| None` | `Option<i64>` | |
| `list[int \| None]` | `Vec<Option<i64>>` | |
| `dict[str, float]`, `Mapping[str, float]` | `serde_json::Value` | |
| `dict[int, str]`, `dict` | `serde_json::Value` | |
| `tuple[int, int]`, `set[str]`, `frozenset[str]` | `serde_json::Value` | |
| `int \| str`, `Union[int, str]` | `serde_json::Value` | |
| `Literal['a', 'b']` | `String` | |
| `Literal[1, 2, 3]`, `Literal[-1, 0]` | `i64` | |
| `Literal[True]` | `bool` | |
| `Literal[1, None]` | `Option<i64>` | |
| `Annotated[int, 'items per page']`, `typing.Annotated[int, "n"]` | `i64` | the type is the first argument; the rest is metadata |
| `Any`, `object` | `serde_json::Value` | |
| `Callable[[int], int]` | refused | takes or returns a function |
| `Iterator[int]`, `Generator[int, None, None]` | refused | a lazy iterator |

A parameter with no hint takes the type of its default, else `f64` if the body uses it as a number,
else `serde_json::Value`. These count: `-`, `/`, `//` and `**` with it; a comparison with a number
literal (`x < 1`); `min`, `max`, `abs`, `round`, `divmod` and `math.*` calls; `*` next to a float
literal (`x * 0.5`); `+` next to a number literal; `%` after one. `x * 2` does not, since `"ab" * 2`
repeats a string. Only a plain parameter name as an operand or call argument counts: `(x) - 1`, `-x` and
`abs(f(x))` do not. `*args`, `**kwargs`, generators and decorators other than `@cache` and
`@lru_cache` are refused.

A `serde_json::Value` holds what JSON cannot as one-key markers, the ones recordings use:
`{"$tuple": [1, 2]}` is the tuple `(1, 2)`, `{"$set": [...]}` a set, `{"$bytes": [...]}` bytes. A date
or time crosses as its `isoformat()` text: `{"$datetime": "2026-01-01T00:00:00"}`, `{"$date": ...}`,
`{"$time": ...}`. A `timedelta` is `{"$timedelta": [days, seconds, microseconds]}` and a `range`
`{"$range": ["start", "stop", "step"]}`. Another spelling, such as `{"$time": "11:25"}`, stays a dict.

A dict that reads like a marker, such as the MongoDB update `{"$set": {"name": "x"}}`, crosses under
`$object` both ways: the port gets and returns `{"$object": {"$set": {"name": "x"}}}`, and Python
sees the dict. A type of the port's own (a struct, a `BTreeMap`) is read and written as before: a
parameter gets the dict without the escape, and a map it returns with a marker key, such as
`{"$set": ...}`, still reaches Python as that marker.

With `--float-tolerance`, `diff` and `shadow` still distinguish the Python dicts
`{"$float": "1.0"}` and `{"$float": "1.00"}`. Their values are strings. A float under
the same key, as in `{"$float": 1.0}`, gets the usual tolerance.

### Dataclass and pydantic results

What a port returns reaches Python as plain data, never as an instance of a class. So `bridge`
keeps a function in Python when its return hint names a class of the same file, and when the class
comes from another file, `diff` reports a mismatch at `$object`. Put a small module next to the
originals that returns their results as plain data, and bridge that module as the unit:

```python
# app/services/_units.py
from dataclasses import asdict

from app.services.plan import compute_plan


def plan_data(size: int) -> dict:
    return asdict(compute_plan(size))
```

For a pydantic model, return `compute_plan(size).model_dump()`. The function your app calls then
rebuilds its object from that data:

```python
# app/services/plan.py, where compute_plan holds the original code
def build_plan(size: int) -> Plan:
    from app.services._units import plan_data

    return Plan(**plan_data(size))
```

`enable` switches `plan_data`, so `build_plan` gets its data from the port, and from `compute_plan`
again after `disable`. The import is inside the function because the two modules import each other.
`Plan(**data)` is enough for a flat dataclass: build nested ones from their own dicts, and use
`Plan.model_validate(data)` for a pydantic model.

`gate`'s `size` compares the port with the files the recorded cases ran, here `plan.py` with the
small module, not with the few lines of the small module alone.

## Go

| Source type | Port type | Notes |
|---|---|---|
| `string` | `String` | |
| `bool` | `bool` | |
| `int`, `int8`, `int16`, `int32`, `int64` | `i64` | |
| `uint8`, `uint16`, `uint32`, `byte`, `rune` | `i64` | |
| `uint64`, `uint` | `u64` | |
| `uintptr` | `usize` | |
| `float32`, `float64` | `f64` | |
| `[]string` | `Vec<String>` | |
| `[]uint64` | `Vec<u64>` | |
| `[]byte`, `[]uint8` | `Vec<i64>` | a direct argument crosses as a list of numbers on both the JSON and binary paths. A nil slice gives an empty list. |
| `[4]int`, `[32]byte` | `Vec<i64>` | exactly that many items: a list of another length is refused, not padded or cut |
| `[2]uint64` | `Vec<u64>` | |
| `map[string]int` | `serde_json::Value` | |
| `Point` | refused | uses the type `Point`, which is not a struct of plain fields declared in this file |
| `map[int]string` | refused | JSON object keys are strings |
| `*Point` | refused | takes or returns a pointer |
| `func(int) int` | refused | takes or returns a function |
| `chan int` | refused | takes or returns a channel |
| `any`, `interface{}` | refused | values of any type |
| `[][4]int` | refused | fixed-size array inside another type |
| `[2][]byte`, `[2]map[string][]byte` | refused | a fixed-size array of byte slices crosses as base64 |
| `time.Time` | refused | from another package |

Each direct `[]byte` or `[]uint8` argument gets its own Rust vector. If the port takes one by
`&mut` and it overlaps another byte slice argument, the Go wrapper panics before calling Rust.
In shadow mode, the same overlap counts as a mismatch and the caller gets the original Go
result and writes. Disjoint slices of the same array and overlapping read-only arguments are allowed.

The Go shadow treats two NaNs as a match and distinguishes positive and negative zero.
This applies to `float32` and `float64` in return values and in arguments changed by
the call, including floats inside structs, maps, slices and arrays.

A trailing `error` result is dropped from the port type: the Rust function returns `Err` where the
Go one returns an error. Two or more other results cross as one `serde_json::Value` array. An
`error` parameter, a generic function and a variadic one are refused. A pointer can cross in one
place only: as the result of the function that makes a [struct with methods](#structs-with-methods).

When two exported sentinel errors have the same message, return the intended name from Rust,
for example `Err("ErrNotFound".into())`. The Go shadow compares the message and which exported
sentinels match through `errors.Is`, including when the error is wrapped.

The Go wrapper and shadow also export aliases of these errors. For example, if a package
declares `var ErrLegacy = ErrOld` and `var ErrOld error = ErrNotFound`, all three names
refer to the same error within each generated package. The declarations can appear in any
order across the package's files. A variable declared as `any` or an empty interface
does not expose `Error()`, so the generator skips it.

If a sentinel is named `Calls` or `Mismatches`, the shadow keeps that name for the
error and appends underscores to the corresponding counter until its name is free.

A struct with an unexported field or a `json:"-"` field is refused as well, and the reason names the
field: the wrapper writes only the visible fields, so the port would never see its value.

Go strings can hold arbitrary non-UTF-8 bytes. A port that keeps `String` receives one U+FFFD per
invalid byte (matching Go's `range` and `utf8.DecodeRune`); a port that needs byte-exact string
round-trips can declare a Go `string` parameter or result as `Vec<u8>` (or `Vec<Vec<u8>>` for
`[]string` / `[N]string`) in `src/port.rs` and run `rust-anything refresh`. The same `Vec<Vec<u8>>`
works for a named slice such as `type Words []string` and its aliases. No other list of numbers can
hold a Go string: `refresh` and `build` refuse `Vec<i64>` there, and name the function, the parameter
or result, and the type to use. A string inside a struct, a map or another `serde_json::Value`
argument arrives as text, with one U+FFFD per invalid byte; a `serde_json::Value` result can hold
bytes as `{"$bytes": [...]}`. Batch item and result types still use `String`, while fixed Go batch
`string` parameters accept `Vec<u8>`.

### Structs with methods

A struct that callers make with `New<Type>` (or `New`) and use through its methods is ported as a
whole, with its state:

```go
type Store struct {
	mu    sync.Mutex
	items map[string]int
	limit int
}

func NewStore(limit int) (*Store, error)
func (s *Store) Put(key string, n int) error
func (s *Store) Count() int
```

```rust
/// Port of class `Store` (`store/store.go:5`).
pub struct Store {
    items: HashMap<String, i64>,
    limit: i64,
}

impl Store {
    pub fn new(limit: i64) -> Result<Self, String>
    pub fn put(&mut self, key: String, n: i64) -> Result<(), String>
    pub fn count(&self) -> i64
}
```

Keep the line `/// Port of class ...` above the struct, `refresh` finds the port by it. Unexported
fields can have any type, because they stay inside the port. Parameters and results follow the table
above.

The Go wrapper has the same type, constructor and methods, with the same signatures and errors. A
value of it is a number for the Rust value, which is freed when Go's garbage collector drops the
last copy. Calls on one value run one after another, and calls on two values can run at the same
time. A panic in one call does not stop the calls after it.

A type stays in Go with all its methods, and `bridge` says why, when:

- it has an exported field, an embedded type or a type parameter
- its constructor or one of its exported methods is refused by the table above, changes an argument
  or prints
- one of them, or a function of the package that it calls, reads the clock, random numbers or the
  environment, or starts a goroutine that goes on after the call
- a method compares its receiver with `nil`: the wrapper has no Rust value to ask then
- its constructor can return nil without an error
- its constructor returns the value itself (`T`, not `*T`) and a method has a pointer receiver
- a method waits for another goroutine, on a channel, `sync.Cond` or `sync.WaitGroup` of the struct,
  or returns with a mutex locked
- none of its methods returns anything, so there is nothing to compare

What is different from the original in the wrapper:

- `Store{}` and `new(Store)` have no Rust value: their first method call panics and says so.
- A copy of a value is the same value, and two values cannot be compared with `==`.
- Slices and maps cross as copies. A later change to one is not seen on the other side.
- A method that waits for another call on the same value, in a way `bridge` does not see, waits
  forever.
- Go's garbage collector does not see how much memory a Rust value holds, so it can free dropped
  values late. A program that makes many large ones needs more memory than with the original.

The port's struct must be `Send`, because Go can call it from any goroutine: no `Rc` in it.

A method can read and write files. As for every Go port, `gate` then says that nothing looked for
files: check those by hand.

## C

`bridge` passes C scalars at the C ABI, so the port keeps their width and sign.

| Source type | Port type | Notes |
|---|---|---|
| `int` | `std::ffi::c_int` | |
| `unsigned int` | `std::ffi::c_uint` | |
| `short` | `std::ffi::c_short` | |
| `unsigned short` | `std::ffi::c_ushort` | |
| `long` | `std::ffi::c_long` | 32 bits on Windows |
| `unsigned long` | `std::ffi::c_ulong` | |
| `long long` | `std::ffi::c_longlong` | |
| `unsigned long long` | `std::ffi::c_ulonglong` | |
| `char` | `std::ffi::c_char` | |
| `signed char` | `std::ffi::c_schar` | |
| `unsigned char` | `std::ffi::c_uchar` | |
| `int8_t` | `i8` | |
| `int16_t` | `i16` | |
| `int32_t` | `i32` | |
| `int64_t` | `i64` | |
| `uint8_t` | `u8` | |
| `uint16_t` | `u16` | |
| `uint32_t` | `u32` | |
| `uint64_t` | `u64` | |
| `size_t`, `uintptr_t` | `usize` | |
| `ssize_t`, `ptrdiff_t`, `intptr_t` | `isize` | |
| `float` | `f32` | |
| `double` | `f64` | |
| `bool`, `_Bool` | `bool` | |
| `void` | `()` | |
| `long double`, `wchar_t` | refused | not a C scalar the bridge knows |

The specifiers may come in any order (`long unsigned int`), and `const` and `volatile` are
ignored. An `enum` is `std::ffi::c_int`, and a project `typedef` of a scalar is that scalar.

A function with an old-style (K&R) parameter list stays in C: C passes its `char` and `short`
arguments as `int` and its `float` ones as `double`.

Pointers depend on the parameter next to them:

- `const char *` is a string: `Option<&[u8]>`.
- A `const` byte pointer (`const uint8_t *`, `const void *`) followed by an integer length is
  `&[u8]`, and the length is left out of the port.
- A writable byte pointer (`char *`, `uint8_t *`) with a size parameter is `&mut [u8]`.
- A pointer to a scalar the function writes (`int *`, `size_t *`) is `Option<&mut T>`, with `T`
  the scalar's port type.
- `char **` that points into one of the string parameters is `Option<&mut Option<usize>>`, an
  offset into that string. A returned pointer into one is `Option<usize>`.
- A struct passed by value whose fields are all scalars becomes a `#[repr(C)]` struct in the port.

Any other pointer, array or function pointer parameter is refused ("ownership must be designed"),
and so are any other returned pointer ("who frees it must be designed"), a returned function
pointer or pointer to an array, and variadic functions.

## Java

| Source type | Port type | Notes |
|---|---|---|
| `String`, `CharSequence` | `String` | |
| `int`, `long`, `short`, `byte`, `Integer`, `Long` | `i64` | a boxed `Integer` is not optional |
| `double`, `float`, `Double`, `Float` | `f64` | |
| `boolean`, `Boolean` | `bool` | |
| `void` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `int[]`, `List<Integer>`, `ArrayList<Integer>`, `Collection<Integer>`, `Iterable<Integer>` | `Vec<i64>` | |
| `Map<String, Integer>`, `HashMap<String, Integer>` | `serde_json::Value` | |
| `Optional<String>` | `Option<String>` | |
| `OptionalInt` | `Option<i64>` | |
| `List<? extends CharSequence>` | `Vec<String>` | in a parameter; refused in a result |
| `Map<Integer, String>` | refused | JSON object keys are strings |
| `List<? super String>` | refused | uses a wildcard |
| `char`, `Character` | refused | a UTF-16 code unit |
| `Object` | refused | values of any type |
| `TreeSet<String>`, `SortedSet<String>`, `NavigableSet<String>`, `LinkedHashSet<String>` | `Vec<String>` | in the set's order; repeated elements are a mismatch |
| `Set<String>`, `HashSet<String>` | refused | an unordered collection |
| `BigInteger`, `BigDecimal` | refused | an immutable JDK value: bridge a `public static` seam that takes and returns its `toString()` text |
| `Function<Integer, Integer>`, `UnaryOperator<Integer>`, `Runnable` | refused | takes or returns a function |
| `Stream<String>` | refused | a lazy sequence |

Generic and variadic methods are refused.

`java.math.BigDecimal` and `BigInteger` hold no state, so unlike other classes their reason is not
passed to callers: a seam such as `String feeText(String amount)` that returns
`Fees.fee(new BigDecimal(amount)).toString()` is bridged. A method that also reads a singleton, a
static field, the clock or the default locale keeps that reason, and a project class named
`BigDecimal` is still a class.

A type written in full maps as the JDK type only under its own package: `java.lang.String` is a
`String`, while `com.acme.String` or `com.acme.List<Integer>` is a project class.

## Kotlin

| Source type | Port type | Notes |
|---|---|---|
| `String` | `String` | |
| `Int`, `Long`, `Short`, `Byte` | `i64` | |
| `Double`, `Float` | `f64` | |
| `Boolean` | `bool` | |
| `Unit` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `String?` | `Option<String>` | |
| `List<Int>`, `MutableList<Int>`, `ArrayList<Int>`, `Array<Int>`, `IntArray`, `LongArray` | `Vec<i64>` | |
| `List<Int?>` | `Vec<Option<i64>>` | |
| `DoubleArray` | `Vec<f64>` | |
| `BooleanArray` | `Vec<bool>` | |
| `Map<String, Int>`, `HashMap<String, Int>` | `serde_json::Value` | |
| `LinkedHashSet<String>` | `Vec<String>` | in the set's order; repeated elements are a mismatch |
| `List<out CharSequence>` | `Vec<String>` | in a parameter; refused in a result |
| `List<in String>` | refused | uses a projection |
| `UInt`, `ULong`, `UShort`, `UByte` | refused | an unsigned type the Java wire cannot carry |
| `ByteArray`, `ShortArray`, `FloatArray` | refused | which the Java wire cannot carry yet |
| `Char`, `CharArray` | refused | UTF-16 code unit |
| `Any` | refused | values of any type |
| `Set<String>`, `MutableSet<String>`, `HashSet<String>` | refused | an unordered collection |
| `Pair<Int, Int>` | refused | no tuple in the dialect |
| `(Int) -> Int` | refused | takes or returns a function |
| `Sequence<Int>` | refused | a lazy sequence |

`vararg` parameters are refused.

## C#

| Source type | Port type | Notes |
|---|---|---|
| `string` | `String` | |
| `int`, `long`, `short`, `byte`, `sbyte`, `uint`, `ushort` | `i64` | |
| `double`, `float` | `f64` | |
| `bool` | `bool` | |
| `void` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `int?`, `Nullable<int>` | `Option<i64>` | |
| `int[]`, `List<int>`, `IEnumerable<int>`, `IReadOnlyList<int>`, `HashSet<int>`, `ISet<int>` | `Vec<i64>` | a set crosses as an array |
| `Dictionary<string, int>` | `serde_json::Value` | |
| `ulong`, `nint`, `nuint` | refused | wider than a JSON-safe integer |
| `decimal` | refused | a 128-bit decimal no JSON number keeps exactly |
| `Dictionary<int, string>` | refused | JSON object keys are strings |
| `(int, string)`, `(int Count, int Width)` | `serde_json::Value` | crosses as a JSON array `[3, 10]`; element names are compile-time only, so the recording keeps values, not names |
| `(int, int, int, int, int, int, int, int)` | refused | whose tail `ValueTuple` the converter cannot read back |
| `char` | refused | a UTF-16 code unit |
| `object`, `dynamic` | refused | values of any type |
| `Func<int, int>`, `Action<int>` | refused | takes or returns a delegate |
| `Task<int>` | refused | is async |
| `DateTime`, `Guid` | refused | uses the type |

A record, class or struct declared in the project crosses as `serde_json::Value` when:

- it is `public`, and not `static`, `abstract` or generic, and has no base list (it neither
  derives from a class nor implements an interface);
- its name is declared once in the project (two classes named `Point` in different namespaces
  refuse both);
- it has no constructor that takes arguments and no public instance fields (static fields are
  fine);
- no public instance auto-property has a `private`, `protected` or `internal` accessor
  (`{ get; private set; }`), whose value would be lost;
- it has at least one property, and each property's type crosses (a `decimal` property refuses
  it, and so does a type that contains itself).

Its properties are the public instance auto-properties with `get` and `set` or `init`
(`{ get; set; }`, `{ get; init; }`), plus a positional record's parameters, as in
`public record Point(double X, double Y)`. Other members, such as a getter-only `{ get; }` or a
static property, are left out and their types are not checked.

`ref`, `out`, `in` and `params` parameters and generic methods are refused. So is a parameter whose
default is not a literal (`int width = Width`): the wrapper is another class and cannot see the
name. Numbers, strings, `true`, `false`, `null`, `default` and the constants of a built-in type
(`int.MaxValue`, `long.MinValue`) are copied as written.

## Ruby

Types are read from the YARD tags in the comment right above the `def`: `@param name [Types]` (or
`@param [Types] name`) and `@return [Types]`. The table shows what goes between the brackets.

| Source type | Port type | Notes |
|---|---|---|
| `String`, `Symbol` | `String` | |
| `Integer` | `i64` | |
| `Float`, `Numeric` | `f64` | |
| `Boolean`, `true`, `false` | `bool` | |
| `nil` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `String, nil` | `Option<String>` | |
| `Array<String>` | `Vec<String>` | |
| `Array` | `Vec<serde_json::Value>` | |
| `Hash{String => Integer}`, `Hash{Symbol => Integer}` | `serde_json::Value` | a `Symbol` in a type tag keeps the method in Ruby: the recording would use Strings |
| `Hash<String, Integer>`, `Array(String)` | `serde_json::Value` | not read: write `Hash{K => V}` and `Array<T>` |
| `Integer, Float`, `Object` | `serde_json::Value` | |

A parameter with no tag takes the type of its default, else `f64` if the body does arithmetic with
it, else `serde_json::Value`. `*args`, `**options`, blocks and methods that `yield` are refused.

## PHP

Types are read from the declarations and from phpdoc (`@param int[] $xs`, `@return list<string>`).
A declared type wins, except `array` and `mixed`, where a phpdoc type is used when there is one.

| Source type | Port type | Notes |
|---|---|---|
| `string` | `String` | |
| `int` | `i64` | |
| `float` | `f64` | |
| `bool`, `true`, `false` | `bool` | |
| `void` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `null` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `?int`, `int\|null` | `Option<i64>` | |
| `int[]`, `list<int>`, `array<int>` | `Vec<i64>` | |
| `array<int, int>`, `array<string, int>` | `serde_json::Value` | an array with keys is a map: `[1 => 10]` encodes as `{"1": 10}` |
| `array`, `iterable`, `mixed` | `serde_json::Value` | |
| `int\|string` | `serde_json::Value` | |
| `array{a: int}` | `serde_json::Value` | a shape is not read |

A parameter with no type takes the type of its default, else `serde_json::Value`. A parameter
taken by reference (`int &$n`) becomes `&mut T` in the port, and `record` keeps its value after the
call. A declared `callable` or class type, `...$args` and generators are refused. A
function whose default names a constant the file declares with `const`, or one imported with
`use const`, stays in PHP: the wrapper copies neither.

A public static method of a class crosses the bridge like a function only when the wrapper can
replace the class's file: one declaration, no top-level code (a `define`, a `require` or a side
effect), a `final` class, every public member a static method and no static property. A class
that is not final keeps its static methods in PHP, and so does one with a public instance method,
a non-public constructor, a public constant or property, a static property, a trait, a parent, an
interface, a method that returns by reference, or a default that names a class constant or an
imported constant, uses `__LINE__`, `__FILE__` or `__DIR__`, or creates an object. The reason: the
generated wrapper replaces the whole class and the whole file with a `final class`, PHP has no
partial classes, and a non-final original could be extended elsewhere. Private and protected
instance helpers other than the constructor do not block: the wrapper has no instance methods,
and the port carries their logic. A class with one kept method keeps all its methods, whether the
reason is a `void` return or `--keep`.

## PowerShell

Types are read from the `[type]` before each parameter in `param()`, and the result from
`[OutputType()]`. `System.` is optional, and case does not matter.

| Source type | Port type | Notes |
|---|---|---|
| `[string]` | `String` | |
| `[int]`, `[long]`, `[byte]`, `[uint32]` | `i64` | |
| `[double]`, `[float]`, `[single]` | `f64` | |
| `[bool]`, `[switch]` | `bool` | |
| `[string[]]` | `Vec<String>` | |
| `[array]`, `[object[]]` | `Vec<serde_json::Value>` | |
| `[hashtable]`, `[ordered]`, `[pscustomobject]`, `[object]` | `serde_json::Value` | |
| `[uint64]`, `[ulong]` | refused | wider than a JSON-safe integer |
| `[decimal]` | refused | a 128-bit decimal no JSON number keeps exactly |
| `[char]`, `[char[]]` | refused | `char` is a UTF-16 code unit |
| `[datetime]`, `[guid]` | refused | takes a .NET object |
| `[scriptblock]` | refused | takes a script block |

An untyped parameter is `serde_json::Value`. A parameter that is untyped or typed as an array,
`[hashtable]`, `[ordered]`, `[pscustomobject]` or `[object]` is `Option<T>`, unless it is
`Mandatory` or has a default other than `$null`. A result type the table refuses is
`serde_json::Value`. Filters, workflows and functions that read the pipeline are refused.

## Swift

Types are read from each parameter's annotation and the `->` result. `Swift.` is optional.

| Source type | Port type | Notes |
|---|---|---|
| `String` | `String` | |
| `Int`, `Int64`, `Int32`, `Int16`, `Int8`, `UInt32`, `UInt16`, `UInt8` | `i64` | |
| `Double`, `Float` | `f64` | |
| `Bool` | `bool` | |
| `Void`, `()` | refused | returns nothing: the recording only compares return values, so a port that does nothing would pass |
| `Int?`, `Optional<Int>` | `Option<i64>` | |
| `[String]`, `Array<String>` | `Vec<String>` | |
| `[String: Int]`, `Dictionary<String, Int>` | `serde_json::Value` | |
| `UInt`, `UInt64` | `u64` | the port keeps the upper half of the range; an optional or an array follows (`Option<u64>`, `Vec<u64>`) |
| `[Int: String]` | refused | JSON object keys are strings |
| `Set<Int>` | refused | uses a `Set`, whose order changes from run to run |
| `(Int, String)` | refused | uses a tuple |
| `Character` | refused | uses a `Character`: one grapheme cluster |
| `Substring` | refused | shares its string's storage |
| `(Int) -> Int` | refused | takes or returns a closure |
| `inout Int` | refused | takes an `inout` parameter |
| `Any`, `AnyObject` | refused | values of any type |
| `Decimal` | refused | a decimal no JSON number keeps exactly |
| `Date`, `Data`, `URL` | refused | uses the Foundation type |
| `Point` | refused | uses the class `Point` |

A parameter's default stays in the wrapper, which passes every argument, so the port's parameter
is the plain type. Generic, `async` and `rethrows` functions, variadic parameters and `@objc`
functions are refused, and so are methods and functions in an `extension`: a unit is a file's
top-level functions.
