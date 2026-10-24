# A user's guide to Laser v0

This guide covers what the `laser` toolchain accepts today, the v0 subset
of [LLP 0001.018](../llp/0001.018-laser-v0-implementation.spec.md). It was
written from what a programmer new to Laser had to look up while writing
their first package ([rung 0 of LLP 0008](../ladder/00-baseline/laser/DIARY.md)).
Anything outside this subset is rejected with `E_UNSUPPORTED` naming the
construct; `laser why <CODE>` explains any diagnostic code.

## A package

A package is a directory with a `package.json`:

```json
{"name":"key_encoder","laser":{"edition":"2026","profile":"systems"}}
```

and any number of `.lsr` files. Every top-level item in every file of the
package is visible in every other file; there are no imports. Tests live
in `test "name" { ... }` blocks, conventionally in `tests.lsr`. A program
has `fn main(caps: Caps)`; a library has none. The profile is `portable`
(objects, async, the application library) or `systems` (values, views,
`inout` buffers, checked integer arithmetic).

```sh
laser check <pkg>                # diagnostics as JSON lines; add --human for prose
laser test <pkg> [filter]        # runs test blocks under Pilot, the interpreter
laser test <pkg> --target native --emitter c|rust
laser run <pkg>                  # runs main under Pilot; stdout is the program's
laser build <pkg> --target native --emitter c --out <dir>   # standalone binary
laser fmt <pkg>                  # canonical form; assigns #[id("…")] to items
laser why E_TYPE_MISMATCH        # the rule behind a diagnostic
```

`laser fmt` assigns a stable `#[id("…")]` attribute to each item; leave
them in place. Without `--out`, `laser build` writes to a temporary
directory and prints its path.

## Items and types

```
#[derive(Eq, Ord, Clone)]
pub enum Value { Null, Bool(bool), Int(i64), String(string) }

pub frozen type Row = { key: string }          // immutable once built
value type Message = { seq: i53, rows: List<Row> }   // copied, no identity
pub object type Watch = { query: string, generation: i53 }  // shared, mutable

pub fn encode(values: []Value, inout out: List<u8>) ! {alloc, trap} { ... }
```

`enum` variants are written `Value.Null`, `Value.Int(n)`; constructors and
patterns use the same spelling. Derive what you compare or copy: `Eq`,
`Ord`, `Clone`, `Hash`, `Debug`, `Display`. The `! {alloc, trap}` after a
signature is the effect row: `alloc` for allocation, `trap` for checked
operations that can fail, `io` for capabilities, `async` for `await`. A
function may omit the row; the examples write rows on public functions and
leave private helpers bare.

Parameter modes: a plain parameter is read-only; `inout x: T` lets the
function mutate the caller's value, and the call site is written without a
marker (`encode(values, out)`); `own x: T` moves the value in.

## Integers

Literals default to `i53`. Types are `i53`, `i64`, `u8`, `size`, and the
other fixed widths. Arithmetic is checked; overflow and division by zero
trap with a code.

- `x as T` is allowed only when it cannot fail. `i53` to `u8` is refused
  with E_TYPE_MISMATCH; write `u8.try_from(x)`, which returns an `Option`,
  and `.unwrap()` it where the range is known.
- `int.try_from(f)` returns `Some` only for finite, integral floats in the
  destination's range, including `-0.0` as zero. Fractional values, NaN,
  infinities, and out-of-range values return `None`. Choose rounding explicitly
  with `f.floor()` or `f.ceil()` before `try_from`.
- Operands of `+ - * / % & | ^ << >>` must have the same type. An untyped
  literal beside an `i64` is being made to take the `i64` type
  (LLP 0008 rung 0, change B1); until that lands, write `n >> 56 as i64`
  or give the literal a typed `let`.
- `i as i64` from a loop index is fine: `i53` widens without failure.

## Collections, bytes, strings

- `List<T>` is the growable list: `let mut xs: List<u8> = []`, `xs.push(b)`,
  `xs.len()`, `xs[i]`, `xs.is_empty()`, `xs.remove(i)`. `[]T` is a read-only
  slice parameter type; a `List<T>` argument converts to it.
- `bytes` is an immutable byte string; `b"..."` is a literal.
  `s.bytes()` gives a string's bytes; `.to_list()` turns bytes into a
  `List<u8>`; `bytes.from_list(xs)` goes back. `bytes` and `[]u8` iterate
  directly in byte order, yielding `u8`: `for b in s.bytes() { ... }`.
  `s.view() -> []u8 @self` reads the string's UTF-8 bytes without a byte/list
  copy: `for b in s.view() { ... }`. It follows `bytes.view()`'s second-class
  rules: no storing in records, escaping captures, or use across `await`.
  Iteration reserves the backing place as it does for lists.
- `string.from_utf8(b)` returns `Result<string, Utf8Error>` and validates bytes.
  `s.strip_prefix(p)` and `s.strip_suffix(p)` return `Option<string>` with an
  owned, valid UTF-8 remainder; an empty pattern succeeds and a miss is `None`.
  `s.slice(start, end) -> Result<string, Utf8Error>` copies a byte-offset range.
  Both offsets must be UTF-8 boundaries, with `start <= end <= s.byte_len()`.
  Failure uses the existing `Utf8Error.InvalidAt { offset: size }` shape:
  invalid/reversed start first, otherwise invalid end. Empty ranges at valid
  boundaries succeed. Unwrapping an error traps with the existing
  `E_UNWRAP_ERR`, just as `string.from_utf8(...).unwrap()` does.
- `Map<K, V>` with `Map.empty()`, `.get(k)` (an `Option`), `.insert(k, v)`,
  `.remove(k)`, `.values()`; `HashMap` and `HashSet` also exist.
- `` `seq=${seq}\nrow=a\n` `` is an interpolated string; `.to_string()`
  formats a number.

Both native emitters support these byte views, iteration, and substring APIs.
C materializes inline string storage through its place when taking a view,
so the pointer survives movement of the string's struct; this may allocate
once. Rust borrows `String`'s bytes. Native retains its existing restrictions
on borrowing across mutation (including Rust's refusal to grow a list while
one of its elements is borrowed). Both native emitters explicitly refuse
string views of computed temporaries or through object aliases, and replacing
or passing backing by `inout` after lending a string view. List `push` and
`extend` preserve viewed string storage. Pilot retains the immutable payload
and supports replacement; native currently applies the conservative restriction
through the remainder of the function.

## Frozen lists

Read a `rows: Frozen<List<Row>>` with `for row in rows { ... }`, or use
`rows.get()` for a read-only `[]Row` slice, such as `rows.get()[0].key`.
Both read the existing payload without copying the list; element reads follow
the usual frozen-value rules. Frozen's own methods win by name, so `rows.get(0)`
is an arity error; use `rows.get()[0]` instead. Other methods such as `rows.len()`
forward to the payload. `rows.clone_payload()` makes an independent owned copy
when mutation is needed. Native currently rejects `Frozen<T>` with `E_UNSUPPORTED`.

## Control flow

`if`/`else`, `while`, `for x in xs`, `for i in 0..n`, `match`. A `match`
arm is an expression: `0 => values.push(Value.Null),`. A statement such as
`assert`, `let`, or `return` inside an arm needs a block:
`Some(b) => { assert b < enc },`. `match` on an `enum` must cover every
variant or end with `_ =>`. `return None` leaves a function early.

## Results, options, discards

`Option<T>` is `Some(x)` or `None`; `Result<T, E>` is `Ok(x)` or `Err(e)`.
Neither may be silently dropped: `let _ = f()` is the explicit discard, and
anything else is E_RESULT_DISCARDED. `.unwrap()` traps on `None`/`Err`.

## Tests and assertions

```
test "handwritten bytes and roundtrip" {
  let mut actual: List<u8> = []
  encode([Value.Null], actual)
  assert actual == [0]
  assert decode(actual) == Some([Value.Null])
}
```

`assert cond` and `assert cond, "message"` report the subexpression values
on failure. Tests may use `Caps.fake()` for fake capabilities (`caps.net`,
`caps.console`, `caps.clock`) and `await yield_now()` to let tasks run.

## Programs and capabilities

```
fn main(caps: Caps) ! {alloc, io, trap} {
  caps.console.print(out.len().to_string())
}
```

Capabilities are passed in, never ambient: `caps.console`, `caps.net`,
`caps.clock`, `caps.fs`, `caps.env`, `caps.random`. A function that uses one
takes it as a parameter and lists `io` in its effect row.

## When something is rejected

Read the code: `laser why E_UNSUPPORTED` and friends print the rule and the
usual fix. The checker and Pilot are meant to agree; if a program checks
clean and then traps with a type error under `laser test`, that is a bug in
the toolchain, not in your program. Report it as a filesystem issue.
