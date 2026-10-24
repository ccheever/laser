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
`caps.clock`, `caps.fs`, `caps.env`, `caps.random`, `caps.args`. A function that uses one
takes it as a parameter and lists `io` in its effect row.

`caps.fs.read_dir(absolute_path)` returns a `Result<Dir, FsError>`.
`dir.read(name)` reads an entire file into `bytes`. Names are relative to the
handle: upward escapes, absolute names, NULs, and backslashes are refused.
Pilot and native resolution use a pinned descriptor walk for whole-file and
streaming reads, including contained symlinks; they never reopen a checked path.
An escape is refused as soon as a resolved component leaves the handle.
Names normalize empty and dot components: `a/` and `a/.` mean `a`.

For large input, `dir.open_read(name) -> Result<ReadFile, FsError>` opens a
buffered binary input resource for a regular file. FIFOs and devices return
`FsError.Io {message: "not a regular file"}` without waiting for a writer.
Bind it with `using`, explicitly `close()` it,
or transfer it to an `own` parameter. `using` closes on normal scope exit,
return, break, continue, and `?` propagation. A straight-line use after close
is `E_USE_AFTER_MOVE`; dynamically repeated use traps with that code.

- `file.read_line() -> Result<Option<bytes>, FsError>` removes only the LF.
  CR, NUL, and non-UTF-8 bytes remain. Empty lines return `Some(b"")`;
  EOF returns `None`, including after a final line without LF.
- A line may contain at most **1,048,576 bytes**, excluding LF. A longer line
  returns `FsError.Io {message: "line exceeds 1048576 bytes"}` and consumes
  through the next LF or EOF; the next call can continue. Native input storage
  stays bounded by the line limit and buffer.
- `file.read_line_into(inout buf: List<u8>) -> Result<bool, FsError>` requires
  a mutable file binding and mutable buffer. It clears and refills the buffer,
  reusing its capacity; `true` includes empty lines, `false` means EOF. The same
  line limit and overflow recovery apply. EOF and errors leave the buffer empty.
  Take an ordinary view (`let line = buf.view()`) to process it before
  the next refill; a live view prevents refilling its buffer.
- `file.read(max: size) -> Result<bytes, FsError>` returns up to `max` bytes
  from the same cursor. Empty means EOF or `max == 0`; do not assume a full read.

Opening requires `{io, alloc}`; reading requires `{io, alloc, trap}`; closing
requires `{io}`. Pilot supports host files and `Caps.fake().fs.seed(...)`.
Fake opens snapshot seeded bytes into an independent cursor: later `seed`,
`write`, or `remove` calls do not change an already open fake reader. Host readers
observe later writes at their descriptor cursor, including append after EOF;
bytes already buffered retain their earlier contents. Use host fixtures to test
concurrent writers.

Pilot retains one trace effect per read call and retains interpreter heap
allocation records. Its memory grows with calls/lines (and captured console
output); `laser run` is not a bounded-memory executor for large logs. The native
emitters provide the bounded input storage described here. `read_line_into`
removes fresh per-line output allocation on native; it also reuses Pilot's list
storage, without bounding Pilot's trace or heap history.

Both native emitters support regular host files in standalone programs;
native tests continue to refuse fake/host authority. No executor preloads a host stream.

```laser
fn process_log(caps: Caps, root: string, name: string) ! {io, alloc, trap} {
  let dir = caps.fs.read_dir(root).unwrap()
  using file = dir.open_read(name).unwrap()
  loop {
    let line = match file.read_line().unwrap() {
      Some(line) => line,
      None => break,
    }
    // Native input storage holds this line and the reader buffer.
    caps.console.print(line.len().to_string().concat(" bytes\n"))
  }
}
```

For reusable storage, use a mutable owner and close it after the loop:

```laser
fn count_lines(dir: Dir) -> size ! {io, alloc, trap} {
  let mut file = dir.open_read("input").unwrap()
  let mut buf: List<u8> = []
  let mut count: size = 0
  while file.read_line_into(buf).unwrap() { count += 1 }
  file.close()
  count
}
```

`caps.args.list() -> List<string>` returns arguments after the program name,
in order, including empty strings. It requires `{io, alloc}`. Pilot receives
only the arguments after `--`: `laser run app.lsr -- input.ops --verbose`.
A native executable receives them directly: `./main-c input.ops --verbose`.
Both native emitters support this capability. Native arguments must be UTF-8;
an invalid argument traps with `E_CONVERSION_FAILED` when the list is read.

```laser
fn main(caps: Caps) ! {alloc, io, trap} {
  let args = caps.args.list()
  for arg in args { caps.console.print(`${arg}\n`) }
}
test "arguments" {
  let caps = Caps.fake()
  caps.args.set_for_test(["input.ops", "--verbose"])
  assert caps.args.list() == ["input.ops", "--verbose"]
}
```

Each `Caps.fake()` starts with empty arguments; `set_for_test` is fake-only.
Returned lists are independent snapshots. Flags after `--`, including
`--ghost`, `--json` and `--help`, belong to the program.

Native string templates support string, integer, float, bool and unit holes,
evaluating and formatting each hole once from left to right. Other Display
types still receive `E_UNSUPPORTED`. `bytes.slice(start, end)` returns an
owned copy of the half-open byte range on Pilot, C and Rust; empty ranges are
valid, while reversed or out-of-range bounds trap with `E_INDEX_OUT_OF_RANGE`.

## When something is rejected

Read the code: `laser why E_UNSUPPORTED` and friends print the rule and the
usual fix. The checker and Pilot are meant to agree; if a program checks
clean and then traps with a type error under `laser test`, that is a bug in
the toolchain, not in your program. Report it as a filesystem issue.

## Draft specification checks

[observed] `invariant <bool>` and `decreases <integer>` clauses precede a
`while` or `for` body. A function may have one `decreases` after its contracts:

```laser
fn count(n: i53) -> i53 decreases n {
  if n == 0 { 0 } else { count(n - 1) }
}
fn walk() {
  let mut remaining = 3
  while remaining > 0 invariant remaining >= 0 decreases remaining {
    remaining -= 1
  }
  for i in 0..3 invariant i >= 0 && i < 3 decreases 3 - i { }
}
```

[inferred] These reversible choices are runtime assertions, with no proof or
ratification. A while invariant is checked before its first condition, even
for zero iterations, and after each body, including `continue` and `break`.
For invariants are checked after binding each element and after its body;
an empty iterable has no binding and performs no clause evaluation. A return
or an existing trap exits without another invariant check. Labeled jumps
check the invariants of every loop they leave, including jumps from a while
condition. Clause reads must remain available on normal, break and continue
exits; moving a value they read is `E_USE_AFTER_MOVE`. This includes a while
condition consuming a clause operand, even if its helper returns false: the
checker conservatively allows for an admitted next iteration (P63).

[observed] Clauses cannot consume owned data, assign, or call through own/inout
arguments or receivers, or use authority/effectful calls (`E_UNSUPPORTED`).
Allocation and traps remain allowed. This purity fence does not enable
ghost reads. Native lowering refuses unlabeled break/continue from a while
condition; Pilot targets the enclosing loop and runs its exit invariants.

[observed] The range-loop clauses above illustrate the syntax: a finite range
already bounds its index and terminates. The key encoder instead uses explicit
while counters to state preservation facts: `out.len() == start + i` for
encoding, and `offset + (7 - i) <= input.len()` for integer decoding. The body
increments the counter before the preservation check. A `for` binding retains
its current element during that check.

[observed] Measures must be integers. Pilot requires a nonnegative value at
each active iteration and at function entry after preconditions, and strict descent between
successive active iterations or calls to the same function already on the
stack (including mutual recursion). Separate calls and loop executions reset
that history. A break, return, or false condition needs no further measure. Following
Dafny's rule (P63, pending ratification), a zero-trip loop checks no measure:
`let n = -1; while n > 0 decreases n { }` passes. A continue checks the
measure only when the next iteration runs.
A failing clause traps with `E_INVARIANT_FAILED` or `E_DECREASES_FAILED`, its
clause span, and contract-style captured operands and subexpressions. The
previous measure also appears in the decrease failure message. Clause
expression traps keep their original code. Function-level requires, ensures and
decreases calls reaching their owner receive `E_SPEC_RECURSION`, including
through invoked callbacks. Ghost and loop clauses receive that error only on
an unconditional path from owner entry through the clause and its callees;
base-case-guarded recursion remains accepted. Properties and tests cannot be
called and skip this recursion walk. Passing a callback alone does not invoke
it: parameter invocations resolve from arguments on each particular call edge.
Unrelated calls, including calls to shared builtins, cannot add targets to that
edge. An actual unresolved invocation on a walked path receives `E_UNSUPPORTED`.
C and Rust emit loop checks and support synchronous noncapturing function-item
callbacks with scalar arguments/results. Function handles use program-local
tags and dispatch through the same checked direct-call IR on both emitters;
captured closures, async, generic, receiver and authority-bearing callback
values remain unsupported. Function measures currently receive `E_UNSUPPORTED` on native targets.
Deep Lean extraction refuses specification clauses until their semantics land.

[observed] `#[trap_free]` records a claim on a function. `laser query symbols`
prints `claims.trap_free: "asserted"`, and test records list the claims in
their executed call closure; ghost-only edges contribute only with `--ghost`.
A claim does not remove `trap` from the effect
row or establish proof; a trap still fails normally.

[observed] `ghost let snapshot = expression` declares immutable scalar
auxiliary state (integers, floats, Boolean, unit, or tuples of these). It is
checked in every build and evaluated only by `laser run/test --ghost` on
Pilot. Runtime code cannot read ghost bindings. Ghost expressions can read
ordinary data, but cannot mutate, consume owned data, use capabilities, or
call effectful functions; allocation and traps remain allowed. Other ghost
data types are explicitly unsupported in this first slice.

```laser
fn increment(n: i53) -> i53 {
  ghost let before = n
  ghost let checked = {
    assert before >= 0
    true
  }
  n + 1
}
property "increment example" {
  ghost let input = 2
  assert increment(input) == 3
}
```

[observed] A `property "name" { ... }` is a checked named block of assertions.
`laser test --ghost` includes properties as test records; `laser run --ghost`
checks them before `main`, each in a fresh test world and root task. Property
failures never prevent later properties or main from running; they retain their
trace and report `E_PROPERTY_FAILED`, making an otherwise successful run fail.
Ghost bindings have distinct frame slots only when enabled; erasure reserves
none. The test CLI refuses incomplete closures; run
reports a hole when execution reaches it. Properties use the same scalar, effect and ownership
fence as ghost initializers. Without the flag, Pilot skips ghost initializers
and property blocks, and native lowering erases them. Native `--ghost` is
refused with `E_UNSUPPORTED`. Quantified properties, record invariants, footprints
(`modifies`/`reads`), and `#[profile(proof)]` enforcement remain unimplemented;
these runtime checks carry no shallow-adequacy or proof claim.

[observed] `invariant`, `decreases`, `ghost`, and `property` are contextual:
ordinary parameters, fields, functions, and locals may use those names.
