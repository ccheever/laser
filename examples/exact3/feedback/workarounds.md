# Laser K workarounds for the Exact3 port

Compiler `3214567e49a7c269f30b969994aa3e2fde1541a2`. The numbers match
[COMPILER-REQUESTS.md](COMPILER-REQUESTS.md) and the files in [repro/](repro/).
R1 to R13 cover the Rust side of the comparison.

Run `python3 examples/check.py` from this directory with `LASER` set
and `TMPDIR` pointing into scratch. This runs the linked examples in
[examples/](examples/), including C and Node callers for shared rows
and a Rust caller for the native owner. Blocks marked `text` show excerpts. The links give complete files.

Each unlabelled fenced example is one file. Use the preparation steps in 10 for
SHA-256 and the native owner command in 25. For the other examples,
run `laser test FILE --json` for files with tests, then build with
`--target=native64 --release --lean --emit-abi "$OUT"` and
`--target=wasm32 --release --lean -o "$OUT/app.wasm"`. Use a separate
scratch directory for each file. The tests run on native -O3, ASan/UBSan
and Pilot. The wasm build is separate. Indentation is one tab per level.
For `laser test --json` require exit zero, `ok` true and a `complete`
entry for every file passed on the command line. Imports alone do
not run sibling tests. The [example checker](examples/check.py)
also checks each test result in the version 2 report.

## Retired workarounds

- **01.** `s.eq_at(off, word)` compares a variable byte-slice needle. Guard the window if a short input should give false (34).
- **03.** Write `(FC_ONE+x)-FC_ONE` or `(1.0+x)-1.0` directly for `x: f32`.
- **06.** `arena_new(n)` enforces the byte budget. Check each `push` result.
- **09.** Use `arena_new(0)` or `pool_new(4)` inside a wasm call. Keep storage and handles inside that call (05, 47).
- **11.** Write `for i in 0..<r.n:` or use a call, cast or wrapping difference as the end. `pending.at(pending.len-1)` works when `pending.len>0`.
- **19.** Write `a*b` for a checked `u64` product. An overflow traps. See 46 for guards and high halves.
- **22.** Assign `o.inner.x=5` directly. Passing a field to an `edit` parameter has a different rule (71).
- **24.** `f64_fmod(x, y)` builds on both targets. See 02 for conversions.
- **28.** `a|b` works for two booleans. Use `or` for short-circuit evaluation.
- **29.** C keywords such as `default` in a field and `signed` or `short` in a parameter compile unchanged.
- **32.** Rebuild in the same cache after adding `@export_abi`. The native archive includes the exported symbol.
- **46.** Write the [guarded product](repro/46-guarded-product.lsrk) or [high half](repro/46-product-high.lsrk) directly. Both run on wasm32 with Clang and LLD 18.1.3, and with Clang 21.1.8 or 22.1.2 and LLD 22.1.6. The compiler supplies `__multi3` when needed. A supplied shim takes precedence. A wrong signature gives `function signature mismatch: __multi3`.
- **49.** Keep the loops together. [Scan](repro/49-scan.lsrk), [nested search](repro/49-nested-search.lsrk), [full queue](repro/49-full-queue.lsrk), [key cache](repro/49-key-cache.lsrk) and [prefix copy](repro/49-prefix-loops.lsrk) build and run directly. Lean approves 2/3, 1/3, 33/34, 8/25 and 7/7 sites respectively. Keep residual checks.

The signed slice workaround for ordinary native owners (05, 25) and
the separate array for private records (18) are also retired. Those
entries retain the restrictions on other uses.

## Checks before you build

### 02. Missing names and numeric conversions

An [undeclared function](repro/02-undefined-call.lsrk) gets LSR0102
and an unknown method gets LSR0107 in direct K checks. A separate
`lower-k` step can leave an unresolved call in Beam. The
[delivery initializer](repro/delivery-undefined-call.md) then returns
success with a zero byte. Check the complete K input before lowering
where possible. For mixed sources see the [delivery scan](../delivery/oracle/check.py)
and compare the actual output bytes against a nonzero reference.
Use `f64_floor(x)` and `f64_trunc(x)` directly. The call
[`u32_to_f32(n)`](repro/24-cast.lsrk) gets LSR0102. Every `u32` fits
exactly in `f64`, so convert through `f64` and round once to `f32`.

```
fn nb_u32_to_f32(n: u32) -> f32:
	return f64_to_f32(u32_to_f64(n))
pub fn test_nb_cast() -> bool:
	return nb_u32_to_f32(5)==5.0
```

### 04. Size the wasm stack

A frame larger than the default 65,536 bytes fails the build.
Keep large buffers in caller storage when possible. To raise the stack
to 1 MiB for [the frame example](repro/04-wasm-stack-frame.lsrk), run

    laser build repro/04-wasm-stack-frame.lsrk --target=wasm32 --release --lean \
      --wasm-ld-arg=-zstack-size=1048576 -o "$OUT/frame.wasm"

The two arguments `--wasm-ld-arg -z --wasm-ld-arg stack-size=1048576`
also work. Leave `--stack-first` in force. A stack reservation does not
reserve the caller's result buffer. Grow memory before writing at
`__heap_base` if the buffer would extend past the end of memory.

### 05. Signed slices and arena bindings

Use `Slice[i64]` directly, including read and edit arguments of an
ordinary native owner (25). The C type for a read is `LaserSliceI64`. Here
the last element of this two-element slice is −5.

```
@export_abi
pub fn last_id(ids: Slice[i64]) -> i64:
	if ids.len==0: return 0
	return ids[ids.len-1]
pub fn test_signed() -> bool:
	var ids: FixedArray[i64, 2]=fixed_new()
	ids[1]=-5
	return last_id(ids.as_slice())==-5
```

An [export with `edit rows: Arena[u32]`](repro/05-arena-binding.lsrk)
gets a native C parameter `LaserArena *` and no Rust binding. Wasm refuses
the export. Keep arenas, pools and handles inside K and export scalars
and slices. To return a variable number of bytes, lend the destination
and report the count. A count below the input length means the caller
must decide whether to retry before publishing anything.

```
// Storage the caller lends, filled up to its capacity. Builds for native and
// wasm32. The count returned tells the caller whether everything fit, so it
// can retry with a larger store.
@export_abi
pub fn st_collect(edit store: Slice[u8], src: Slice[u8]) -> u32:
	facets no_gc, fuel
	var n: u32=0
	for i in 0..<src.len:
		if n>=store.len: break
		store[n]=src[i]
		n=n+1
	return n

fn st_sum(d: Slice[u8]) -> u32:
	facets fuel
	var t: u32=0
	for i in 0..<d.len: t=t+as_u32(d[i])
	return t

pub fn test_st_collect() -> bool:
	var buf: FixedArray[u8, 8]=fixed_new()
	let n=st_collect(edit store: buf.as_mut_slice(), src: b"abc")
	if n!=3: return false
	let all=buf.as_slice()
	let got=all.take(n)
	return st_sum(got)==294
pub fn test_st_full() -> bool:
	var buf: FixedArray[u8, 2]=fixed_new()
	return st_collect(edit store: buf.as_mut_slice(), src: b"abc")==2
```

### 07. Duplicate names in a join

A duplicate [constant](repro/07-duplicate-const.lsrk) or
[function](repro/07-duplicate-function.lsrk) gets LSR0102. Prefix every top-level
name with the file's own prefix. To find collisions before a build, run

    grep -hoE '^(pub )?(fn|const|record|sum|owner) +[A-Za-z_][A-Za-z_0-9]*' joined.lsrk \
      | awk '{print $NF}' | sort | uniq -d

Any line it prints is a duplicate.

### 08. K keywords as fields

The [reserved field](repro/08-keyword-field-hang.lsrk.txt) `out: u32` gets ``expected field name; found `out` ``.
Add a suffix to the K keyword. A C keyword alone needs no suffix.

```
// Suffix the K keyword.
record KwVocab:
	default: u32
	out_: u32
pub fn test_kw_fields() -> bool:
	let v=KwVocab(default: 1, out_: 2)
	return v.default+v.out_==3
```

## Imports, storage and other limits

### 10. Imports, shared records and library code

**One definition per type.** [The dash join](../canvas-painter/dash/research.md)
combines [painter types](../gpu/painter/types.lsrk) and [dash types](../canvas-painter/dash/types.lsrk).
The join puts `record gp_P:` in scope for fields like
`a: gp_P` and `caps: bool`. Give the point a public declaration in
[point.lsrk](examples/nested/point.lsrk). In [frame.lsrk](examples/nested/frame.lsrk)
use that point alongside a flag.

```text
from "point.lsrk" import gp_P
pub record Frame:
	p: gp_P
	caps: bool
```

[The caller](examples/nested/app.lsrk) imports `gp_P` directly as well
as `Frame, choose` from the other file. A second declaration of the same
shape is a different type. Keep checked constructors private. The full
painter and dash declarations also work as two providers with `pub`
and explicit imports. A test reads `s.p.a.x` through `DashSplit`.

**Edit at the call.** [game/store](../game/store/types.lsrk) uses
`GsSpan(first:, count:)`. In [the scalar-output example](repro/10-edit/span.lsrk)
the separate guard `if dst.len==0: return false` precedes `dst[0]=span.count`.
Instead of passing `first` and `count` separately, [put](examples/edits/ops.lsrk)
can now update both a span and the destination across files.

```text
pub fn put(edit span: GsSpan, edit dst: Slice[u32]) -> bool:
	requires span.first<dst.len
	dst[span.first]=span.count
	span.count=0
	return true
```

[Call it](examples/edits/app.lsrk) with `put(edit span:, edit dst: dst.as_mut_slice())`.
Use a precondition only for a caller obligation. A failed `requires`
stops the call before the edits. A normal `false` may follow writes.
For a recoverable short buffer, retain the explicit guard.

Use `u32` or `bool` parameters and fields, lengths, comparisons, logic
and checked `u32` addition, subtraction and multiplication. The
[mask](repro/10-mask/app.lsrk) `requires (span.count&1)==0` gets
LSR0203, `shared records and arenas support in or edit arguments, a scalar or shared Copy result and simple u32 or bool preconditions only`.
Keep that test in the body. Postconditions and projected parameters
also lie outside this import rule.

**Borrow an arena.** [canvas-painter/dash](../canvas-painter/dash/pattern.lsrk)
joins `fn dash_extend(...,edit gaps: Arena[u32],...)` with its caller.
Move the push into [a public sibling](examples/arena/ops.lsrk).

```text
pub fn append(edit gaps: Arena[u32], bits: u32) -> bool:
	return gaps.push(bits)
```

[The root](examples/arena/app.lsrk) imports `append`, creates
`var gaps: Arena[u32]=arena_new(4)` and calls `append(edit gaps:, bits: 7)`.
One word fits. The next push returns false. The arena stays inside one
wasm invocation. Keep the borrowing function internal to the graph.
Either `--wasm-shim` or `--wasm-ld-arg` on [this graph](repro/10-arena/app.lsrk)
gives `Wasm arena loans between modules exclude custom shims and linker arguments`.
For that combination keep the private helper in the calling file.
[Read](repro/83-read.lsrk) and [edit](repro/83-edit.lsrk) views of
`Arena[u32]` get ``[LSR0107] unknown Arena method `as_slice` `` and
``[LSR0107] unknown Arena method `as_mut_slice` ``. Pass the arena to the
helper directly as in [web/history](../web/history/BLOCKERS.md).

K refuses [`use std.sha256`](repro/10-std-import.lsrk). In Beam, use
[the direct import](repro/10-std-import-target.lsr) with `--std-dir "$STD"`.
For K, save the example below as `digest.lsrk`. Checking this input
alone gets LSR0102. Lower it first, then check and test the joined file.
Set `STD` to the repository's `std/` directory and run these commands
in a scratch directory.

    laser lower-k digest.lsrk > lowered.lsr
    (grep -v '^use ' "$STD/sha256.lsr"; cat lowered.lsr) > digest_joined.lsr
    laser check digest_joined.lsr
    laser test digest_joined.lsr --json
    laser build digest_joined.lsr --target=wasm32 --release --lean -o digest.wasm

```
// sha256_digest comes from std/sha256.lsr, joined in by the commands above.
pub fn hs_first(msg: Slice[u8]) -> u8:
	let d: FixedArray[u8, 32]=sha256_digest(msg)
	return d[0]
pub fn test_hs_first() -> bool:
	return hs_first(b"abc")==186
```

### 82. Lend rows of a shared numeric record

[game/store/holds](../game/store/holds/bounded.lsrk) packs a span with
`stack[i+4]=h.shape.terms.first` and `stack[i+5]=h.shape.terms.count`.
Where both sides can adopt a row layout, use [one shared declaration](examples/rows/types.lsrk)
and replace the two field copies with one [row copy](examples/rows/ops.lsrk).

```text
from "types.lsrk" import GsSpan
pub fn copy(src: Slice[GsSpan], edit dst: Slice[GsSpan]) -> bool:
	if src.len==0 or dst.len==0: return false
	dst[0]=src[0]
	return true
```

[The entry](examples/rows/app.lsrk) calls `copy(src:, edit dst:)`.
Supply separate initialized arrays as in the [C](examples/rows/driver.c)
and [wasm](examples/rows/driver.cjs) callers. Keep any external packed
format at its boundary. Every field, including nested fields, must be
numeric. [`Slice[gp_Contour]`](repro/82-flag-row/app.lsrk) gets LSR1003,
`gp_Contour.closed needs a fixed-width numeric type or ordinary numeric record`.
Pass [one contour](repro/10-contour/app.lsrk) at a time or separate the flags.

### 12. Lend initialized arena bytes at the owner

The [borrowed parameter](repro/12-borrowed-arena.lsrk) in
`fn read(edit a: Arena[u8])` cannot call `a.as_slice()`.
Index a borrowed arena directly or take the view at the local owner
and pass the slice. End the view before growing or clearing the arena.

```
fn length(a: Arena[u8]) -> u32:
	return a.len
fn first(data: Slice[u8]) -> u8:
	if data.len==0: return 0
	return data[0]
pub fn test_bytes() -> bool:
	var a: Arena[u8]=arena_new(0)
	if not a.push(1): return false
	if length(a)!=1: return false
	if true:
		let w=a.as_mut_slice()
		w[0]=3
	let b=first(a.as_slice())
	if not a.push(4): return false
	return b==3 and length(a)==2
```

### 13. Pilot fuel

Pilot shares slice windows. Keep the slice helper in the test.
The default budget is 5,000,000 steps per test. When `fuel_exhausted`
is nonzero, check termination, then retry a bounded test with more fuel.

    laser test repro/13-pilot-fuel.lsrk --pilot-fuel 200000000 --json

Read `passed`, `failed`, `failures` and `fuel_exhausted` together.
The [2 MiB slice test](repro/13-pilot-slice-copy.lsrk) needs
`--wasm-ld-arg=-zstack-size=4194304` for wasm. Fuel does not set the stack size.

### 47. Internal wasm storage and the stack pointer

With Ubuntu LLD 18.1.3, [a module that calls `arena_new(0)` and `bytes.fill(n, 1)`](repro/47-storage-export.lsrk)
exports `__heap_base` and omits `__stack_pointer`. Reading
`e.__stack_pointer.value` fails in the host. LLD 22.1.6 exports both.
The compiler storage test requests the global explicitly and passes
with both linkers. Keep the internal arena. For caller buffers, use a reserved memory range
or grow memory and use the old end. Do not depend on the stack pointer
or treat the heap base as an allocation.

### 18. Arrays, numeric rows and local storage

Put a bounded array in a [private record](repro/18-array-record-field.lsrk)
or [owner](repro/18-array-owner-field.lsrk). Initialize it with `fixed_new()`.
Lend the whole record and guard the index before updating a field.
For an owner build, copy the input to `queue.lsrk` and pass `--owner AfQueue`.

```
record AfQueue:
	buf: FixedArray[u8, 16]
	count: u32
fn af_add(edit q: AfQueue, x: u8) -> bool:
	let at=q.count
	if at>=16: return false
	q.buf[at]=x
	q.count=at+1
	return true
pub fn test_af_add() -> bool:
	var q=AfQueue(buf: fixed_new(), count: 0)
	if not af_add(edit q:, x: 7): return false
	return q.count==1 and q.buf[0]==7
```

Keep this record inside one K module. Making `AfQueue` public gets
`public record fields require a fixed-width integer, float, bool or shared record`.
An `@export_abi` function taking `q: AfQueue` gets LSR1005. Pass the
buffer as a slice and the count as a scalar at that boundary.
[`FixedArray[u8, 1048577]`](repro/18-array-length-limit.lsrk) exceeds the
1,048,576-element limit. Use a caller slice for larger buffers.

Use an [imported numeric row](repro/18-imported-array/app.lsrk) or
a [nested numeric row](repro/18-nested-local.lsrk) directly. In the
[two-file example](examples/local/app.lsrk), a local `FixedArray[Entry, 2]`
holds a span and an ID in each row. The [sibling](examples/local/rows.lsrk)
writes the second row. The caller reads back the change.

```text
var rows: FixedArray[Entry, 2]=fixed_new()
if not put(edit rows: rows.as_mut_slice(), i: 1, id: 7): return false
```

The numeric rule applies recursively. A [nested flag](repro/18-flag-local.lsrk)
gets `[LSR1003] RsPose.t.x needs a fixed-width numeric type or ordinary numeric record`.
Local record arrays have 4,096 bytes of backing per function.
`FixedArray[RsPair, 513]` needs 4,104 bytes and gets LSR1003.

```
record RsPair:
	left: u32
	right: u32
fn sum_rows(rows: Slice[RsPair]) -> u32:
	if rows.len==0: return 0
	return rows[0].left+%rows[0].right
pub fn test_rows() -> bool:
	var v: FixedArray[RsPair, 2]=fixed_new()
	v[0]=RsPair(left: 1, right: 3)
	return sum_rows(v.as_slice())==4
```

Lend a [writable local array](repro/18-local-edit.lsrk) directly with
`sum_rows(edit rows: v.as_mut_slice())`. Binding
`let w=v.as_mut_slice()` first gets ``[LSR0107] unknown method `as_mut_slice` for this receiver``.
Both read-only and editable slices accept nested numeric rows.

```
record RsPair:
	left: u32
	right: u32
record RsInner:
	x: f32
record RsPose:
	t: RsInner
	w: f32
@export_abi
pub fn rs_sum(rows: Slice[RsPair]) -> u32:
	if rows.len==0: return 0
	return rows[0].left+%rows[0].right
@export_abi
pub fn rs_first(edit rows: Slice[RsPose]) -> f32:
	if rows.len==0: return 0.0
	var row=rows[0]
	row.w=row.w+1.0
	rows[0]=row
	return rows[0].w
```

### 14. Payloads on sum variants

A private case takes one [`i32`](repro/14-sum-payload.lsrk)
or [`u32`](repro/14-unsigned-payload.lsrk) field. The
[width test](examples/width/app.lsrk) matches `Width.Definite(raw)`
and widens the binding to `u64`. Both 2³¹ and 2³²−1 survive unchanged.
A [`u64` field](repro/14-wide-payload.lsrk) gets
`K line 2: expected a variant name, Variant(field: i32) or Variant(field: u32)`.
Keep a payload sum private. For other payload types or a stored choice,
use a fieldless sum and a record built through constructors.

```
// A fieldless tag beside its payload. Only the constructors build the record,
// so a reader may trust raw exactly when kind is Definite.
sum SpKind:
	Definite
	MinContent
	MaxContent
record SpAvailable:
	kind: SpKind
	raw: i32
fn sp_definite(raw: i32) -> SpAvailable:
	return SpAvailable(kind: SpKind.Definite, raw:)
fn sp_min_content() -> SpAvailable:
	return SpAvailable(kind: SpKind.MinContent, raw: 0)
fn sp_or(a: SpAvailable, fallback: i32) -> i32:
	match a.kind:
		SpKind.Definite: return a.raw
		SpKind.MinContent: return fallback
		SpKind.MaxContent: return fallback

pub fn test_sp_definite() -> bool:
	return sp_or(a: sp_definite(7), fallback: -1)==7
pub fn test_sp_min() -> bool:
	return sp_or(a: sp_min_content(), fallback: -1)==-1
```

Readers must check the tag before using the payload.

### 15, 16. Named operations, stored choices and traits

[web/modes](../web/modes/compose.lsrk) uses `match op:` with
`WebModesVisitor.Pin` and `WebModesVisitor.Ink`. For a caller that knows
the target, replace `web_modes_apply(op:WebModesVisitor.Ink,index:,edit dst:)`
with `visit(index, edit dst:, op: ink)`. The [two-body example](examples/visitor/app.lsrk)
reduces the pin write to its first byte. The simplest [predicate](examples/pred/app.lsrk)
needs only a private function and a concrete caller.

```
fn apply(x: u32, accept: fn(u32) -> bool) -> bool:
	return accept(x)
fn even(x: u32) -> bool:
	return (x&1)==0
pub fn test_even() -> bool:
	return apply(2, even) and not apply(1, even)
```

Choose one ordinary function from the same module per call. A public
wrapper can choose it for another file. With an editable slice use
`op: fn(index: u32, edit dst: Slice[u8]) -> i64` and
`op(index:, edit dst:)`. Match the target's labels and show the edits
at the outer call as well. Inputs are scalars or scalar slices and the
result is a scalar.

| Refused form | Diagnostic |
|---|---|
| [Public callback input](repro/15-wake.lsrk) | `[LSR0105] function parameters require a private function. Export a wrapper with a concrete target` |
| [No caller](repro/15-function-parameter.lsrk) | ``[LSR0105] `cb_apply` needs a concrete call with a named K function`` |
| [`let later=accept`](repro/15-save.lsrk) | ``[LSR0102] unknown identifier `accept` `` |
| [A field](repro/72-callable-field.lsrk) | `expected one typed field per line` |
| [Return an operation](repro/15-returned.lsrk) | ``[LSR0005] expected type; found `fn` `` |
| [Pass it to another operation parameter](repro/15-forward.lsrk) | `[LSR0105] a call binding an operation requires an ordinary unshadowed caller` |
| [Re-enter through the target](repro/15-recur.lsrk) | ``[LSR0105] recursive call through `__kfn_5_apply_even` `` |
| [`fn(Row) -> bool`](repro/15-input.lsrk) | `use a scalar, Slice[T] or edit name: Slice[T] in fn inputs` |

When the choice is stored, use a sum and dispatch on it. For an open
set supplied by the host, use the request form of 17.

```
// A closed set of operations named by a tag stands in for a function value
// or a trait object. Adding an operation means adding a variant and an arm.
sum CbOp:
	Double
	Square
fn cb_apply(op: CbOp, x: u32) -> u32:
	match op:
		CbOp.Double: return x*2
		CbOp.Square: return x*x
fn cb_map(op: CbOp, edit xs: Slice[u32]) -> u32:
	facets fuel
	for i in 0..<xs.len: xs[i]=cb_apply(op:, x: xs[i])
	return xs.len

pub fn test_cb_map() -> bool:
	var a: FixedArray[u32, 2]=fixed_new()
	a[0]=3
	a[1]=4
	let n=cb_map(op: CbOp.Square, edit xs: a.as_mut_slice())
	return n==2 and a[0]==9 and a[1]==16
```

Write each generic Rust function once per concrete element type.

### 17. K cannot call a host function

There is no `extern` declaration in K. Split the work at each host effect: K
returns a request code, the host performs it and calls K again with the result.

```
// K decides and the host performs. The host driver calls hc_request, does the
// one effect asked for, then calls hc_advance with the effect's result.
// States: 0 start, 1 opened, 2 closed, 3 open failed.
const HC_DONE: u32=0
const HC_OPEN: u32=1
const HC_CLOSE: u32=2
@export_abi
pub fn hc_request(state: u32) -> u32:
	if state==0: return HC_OPEN
	if state==1: return HC_CLOSE
	return HC_DONE
@export_abi
pub fn hc_advance(state: u32, result: i32) -> u32:
	if state==0 and result>=0: return 1
	if state==0: return 3
	if state==1: return 2
	return state

pub fn test_hc_opens_then_closes() -> bool:
	let opened=hc_advance(state: 0, result: 5)
	if hc_request(opened)!=HC_CLOSE: return false
	let closed=hc_advance(state: opened, result: 0)
	return hc_request(closed)==HC_DONE
pub fn test_hc_open_failure_stops() -> bool:
	let failed=hc_advance(state: 0, result: -2)
	return failed==3 and hc_request(failed)==HC_DONE
```

Each suspension point needs a state. The host runs the loop over effects.

### 20, 21, 23, 31, 35. Small statement forms

A `unit` call can stand alone. Bind an unwanted non-unit result with
`let _=f(...)`. Match integers with `if`. A shift by `8*i` works directly,
but [`full>>(63-(finish&63))`](repro/23-masked-count.lsrk) needs a
`u32` local for the count. Write `edit` and the type on each editable
parameter. Write `1.0e-9` with a decimal point.

```
record SfInner:
	x: u32
record SfOuter:
	inner: SfInner
	n: u32
fn sf_mark(edit s: Slice[u8]) -> bool:
	if s.len>0: s[0]=1
	return true
fn sf_fill(edit a: Slice[u8], edit b: Slice[u8]) -> bool:
	if a.len==0 or b.len==0: return false
	a[0]=1
	b[0]=2
	return true
pub fn sf_name(k: u32) -> u32:
	if k==0: return 10
	if k==1: return 20
	return 0
pub fn sf_byte(v: u64, i: u32) -> u64:
	return v>>(8*i)
fn sf_mask(full: u64, finish: u32) -> u64:
	let count: u32=63-(finish&63)
	return full>>count
pub fn test_sf_call() -> bool:
	var a: FixedArray[u8, 4]=fixed_new()
	let _=sf_mark(edit s: a.as_mut_slice())
	return a[0]==1
pub fn test_sf_match() -> bool:
	return sf_name(1)==20 and sf_name(7)==0
pub fn test_sf_nested() -> bool:
	var o=SfOuter(inner: SfInner(x: 1), n: 2)
	o.inner.x=5
	return o.inner.x==5 and o.n==2
pub fn test_sf_shift() -> bool:
	return sf_byte(v: 65280, i: 1)==255 and sf_mask(full: 8, finish: 126)==4
pub fn test_sf_edit() -> bool:
	var x: FixedArray[u8, 4]=fixed_new()
	var y: FixedArray[u8, 4]=fixed_new()
	let ok=sf_fill(edit a: x.as_mut_slice(), edit b: y.as_mut_slice())
	return ok and x[0]==1 and y[0]==2
pub fn test_sf_literal() -> bool:
	let tiny: f64=1.0e-9
	return tiny<1.0 and tiny>0.0
pub fn test_sf_or() -> bool:
	let a=false
	let b=true
	return a|b
```

### 26. Recursion fails the Lean build gate

The [recursive traversal](repro/26-recursion-lean.lsrk) passes `laser test`
and fails `laser build --lean`. Use an explicit stack. Size it for the
input contract. See R12 before imposing a depth limit.

```
// Recursion over a tree becomes a loop over an explicit stack of node ids.
// left[i] and right[i] name node i's children, RC_NONE for no child.
// Returns the node count, or RC_NONE when the pending nodes fill the stack.
const RC_NONE: u32=0xffffffff
fn rc_count(left, right: Slice[u32], root: u32) -> u32:
	facets fuel
	var stack: FixedArray[u32, 64]=fixed_new()
	var top: u32=1
	var seen: u32=0
	stack[0]=root
	while top>0 and seen<left.len:
		top=top-1
		let at=stack[top]
		seen=seen+1
		if at<left.len and at<right.len:
			let l=left[at]
			let r=right[at]
			if l!=RC_NONE:
				if top>=64: return RC_NONE
				stack[top]=l
				top=top+1
			if r!=RC_NONE:
				if top>=64: return RC_NONE
				stack[top]=r
				top=top+1
	return seen

pub fn test_rc_count() -> bool:
	var l: FixedArray[u32, 4]=fixed_new()
	var r: FixedArray[u32, 4]=fixed_new()
	for i in 0..<4:
		l[i]=RC_NONE
		r[i]=RC_NONE
	l[0]=1
	r[0]=2
	l[2]=3
	return rc_count(left: l.as_slice(), right: r.as_slice(), root: 0)==4
```

### 25. Native owners

`--owner Name` cannot be combined with `--target`. Build owners with the native
default and build the portable functions separately. An owner method cannot
[return a record](repro/n25_owner_record_result.lsrk). Return scalars, one
accessor per field. The file name of an owner build must be a valid identifier.

[layout/grid/support](../layout/grid/support/oracle/suite.py) assembles
`schema.read_text()` with `guards.lsrk` and `owner.lsrk` for `GdHolds`.
Move just the declarations out. The [grid range](../layout/grid/shared.lsrk)
becomes `from "types.lsrk" import GdRange` in [the entry](examples/owner/app.lsrk).
Keep only public records and imports in [the sibling](examples/owner/types.lsrk).
From `examples/owner/` run

    laser build app.lsrk --owner Store --release --lean --emit-abi "$OUT"

Adding `--paged` gives `experimental native options require a standalone native K module with --emit-abi`.
Keep paged owners in one file and all owner methods in the entry.

The [signed slice owner](repro/n25_signed_owner.lsrk) copies an `i64`
from `words` to `dst`. Pass signed words directly. Build it from `repro/` with

    laser build n25_signed_owner.lsrk --owner Depth --release --lean --emit-abi "$OUT"

Adding `--paged` gives `unsupported function __ko5_Depth_call_load in page trial`.
For that mode, pass a scalar. Returning `words` from a method with
result `Slice[i64]` gets `a borrowed slice cannot escape an owner method`.
Lend a destination and return the count.

```
owner Depth:
	n: i64=0

	fn load(words: Slice[i64], edit dst: Slice[i64]) -> u32:
		facets no_gc, fuel
		if words.len==0 or dst.len==0: return 0
		n=words[0]
		dst[0]=n
		return 1
```

### 36, 39. Loans

A temporary comparison such as `let same=a.as_slice().eq_at(0, b"ab")`
releases the view. A [named view](repro/36-named-view.lsrk) such as
`let w=buf.take(1)` holds the loan until its block ends. Put the view
in a helper or a smaller block before writing through `buf`.
A call cannot read a field of a value it also passes as `edit`.
For [`lo_step(edit c:, by: c.pos)`](repro/39-edit-and-read.lsrk), read
the field into a local first.

```
record LoCur:
	pos: u32
fn lo_step(edit c: LoCur, by: u32) -> bool:
	c.pos=c.pos+%by
	return true
fn lo_starts(s: Slice[u8]) -> bool:
	if s.len<2: return false
	return s.eq_at(0, b"ab")
pub fn test_lo_view() -> bool:
	var a: FixedArray[u8, 4]=fixed_new()
	let same=lo_starts(a.as_slice())
	a[0]=1
	return not same and a[0]==1
pub fn test_lo_read_first() -> bool:
	var c=LoCur(pos: 1)
	let by=c.pos
	let ok=lo_step(edit c:, by:)
	return ok and c.pos==2

fn replace(edit buf: Slice[u8]) -> u32:
	if buf.len==0: return 0
	var n: u32=0
	if true:
		let w=buf.take(1)
		n=w.len
	buf[0]=1
	return n
pub fn test_end_view() -> bool:
	var buf: FixedArray[u8, 1]=fixed_new()
	return replace(edit buf: buf.as_mut_slice())==1 and buf[0]==1
```

### 37. A record cannot store a slice

Store offsets and pass the bytes beside the record.

```
// Keep offsets in the record and pass the bytes beside it.
record SvRun:
	start: u32
	len: u32
fn sv_first(text: Slice[u8], run: SvRun) -> u8:
	if run.start>text.len: return 0
	let rest=text.tail(run.start)
	if run.len==0 or run.len>rest.len: return 0
	return rest[0]

pub fn test_sv_first() -> bool:
	return sv_first(text: b"hello world", run: SvRun(start: 6, len: 5))==119
pub fn test_sv_outside() -> bool:
	return sv_first(text: b"hello", run: SvRun(start: 9, len: 1))==0
```

### 38. No panic or unwinding

Return the refusal as data.

```
// A refusal is an ordinary result: a status beside the value.
record RfTaken:
	ok: bool
	code: u32
	value: u32
fn rf_take(have, want: u32) -> RfTaken:
	if want>have: return RfTaken(ok: false, code: 1, value: 0)
	return RfTaken(ok: true, code: 0, value: have-want)

pub fn test_rf_refuses() -> bool:
	let r=rf_take(have: 2, want: 5)
	return not r.ok and r.code==1
pub fn test_rf_takes() -> bool:
	let r=rf_take(have: 5, want: 2)
	return r.ok and r.value==3
```

### 40. Argument order and indentation

Labelled constructor and call arguments must be in declaration order. A single
argument needs no label; from two up every argument is labelled, and
`f(edit s:, n:)` puns a variable of the same name. One file uses either tabs or
two spaces, never both.

### 33, 34. File names and slice equality

A hyphen or leading digit works in an ordinary file name, including
[one with a byte-string constant](repro/33-hyphen-file-name.lsrk).
Use an identifier stem for `--owner` or `--check-asm`.

[`a==b` on slices](repro/34-slice-equality.lsrk) gets LSR0105.
Check the lengths before `eq_at`. A comparison past the end traps.
When the caller expects false on a short window, guard the offset
before subtracting it.

```
fn window(s: Slice[u8], off: u32, word: Slice[u8]) -> bool:
	if off>s.len: return false
	if word.len>s.len-off: return false
	return s.eq_at(off,word)
fn same(a,b: Slice[u8]) -> bool:
	return a.len==b.len and a.eq_at(0,b)
pub fn test_window() -> bool:
	return window(s: b"abc", off: 1, word: b"bc") and not window(s: b"abc", off: 2, word: b"bc")
pub fn test_equal() -> bool:
	return same(a: b"x", b: b"x") and not same(a: b"x", b: b"y") and not same(a: b"a", b: b"ab")
```

### 41. Static archives

The system `ar` works on Ubuntu. If the system archiver rejects
`ar rcsD` on macOS, put LLVM's `ar` first on `PATH`, or compile the
emitted C with clang and archive it yourself. The local check covers Linux.

### 48. Preserve bounds for a saved row index

In [a function with many parameters](repro/48-saved-index.lsrk), saving
`let dest=start+prefix+k` before writing three rows leaves the bounds of
`rows[dest+1]` and `rows[dest+2]` unproved. `laser verify FILE --lean`
reports `11/13 sites Lean-certified` and refuses the explicit claims.
Pass `dest` to a small helper that guards the range and does the writes.
The same command reports `14/14 sites Lean-certified` for the two
functions below. The unused inputs reproduce the pressure on tracked
locals. Keep the runtime checks wherever the proof is incomplete.

```
fn put3(edit rows: Slice[u64], dest: u32, src: Slice[u64]) -> u32:
	facets no_gc
	certify no_trap, bounds_eliminated
	if dest>=rows.len or rows.len-dest<3: return 0
	if src.len<3: return 0
	rows[dest]=src[0]
	rows[dest+1]=src[1]
	rows[dest+2]=src[2]
	return rows.tail_mut(dest+3).len

pub fn write(edit rows: Slice[u64], start,prefix,k,a0,a1,a2,a3,a4,a5,a6,a7,a8,a9,a10,a11,a12,a13,a14,a15,a16,a17,a18,a19,a20,a21,a22,a23,a24: u32, src: Slice[u64]) -> u32:
	facets no_gc
	certify no_trap, bounds_eliminated
	if start>=100: return 0
	if prefix>=100: return 0
	if k>=100: return 0
	let dest=start+prefix+k
	return put3(edit rows:, dest:, src:)
```

### Three rules for Lean proofs

Use `laser verify FILE --lean` on each example. Read `sites Lean-certified`.
A successful command can leave runtime checks in place.

**Counted loop.** The compiler proposes slice length bounds at the loop head.
Lean needs a proof on entry, on each back edge and at each `continue`.
Here it approves 4/4 sites. Change only `d[0]=s[k]` to `d[k]=s[k]`
and it approves 3/4. The second loop lacks a proof of `k<d.len`.

```
pub fn copy(s: Slice[u8], edit d: Slice[u8]) -> u32:
	let p=b"x"
	if d.len<p.len or d.len-p.len<s.len: return 0
	for i in 0..<p.len: d[i]=0
	for k in 0..<s.len: d[0]=s[k]
	return 1
```

**Checked addition.** Widen two tracked `u32` values before adding.
Lean approves 1/1. With `a: u32, b: u64` and `return as_u64(a)+b`,
the overflow check remains (0/1). The [literal plus a widened word](repro/80-widen-add.lsrk)
also gets 1/1.

```
pub fn add(a,b: u32) -> u64:
	return as_u64(a)+as_u64(b)
```

**Remainder.** For a positive literal divisor `d`, a fresh
`let r: u32=s%d` establishes `r<=d-1`. Here Lean approves 2/2.
Replace the binding with `var r=s` followed by `r=r%2` or use
`a[s%2]` directly. Each leaves the array bound unproved (1/2).

```
pub fn pick(s: u32) -> u8:
	var a: FixedArray[u8, 2]=fixed_new()
	let r: u32=s%2
	return a[r]
```

### 51, 69. Slice results and element references

[`fn get(a: Slice[u8]) -> Slice[u8]`](repro/51-return-slice.lsrk) returning
`a.take(1)` gets LSR1002. The proposed
[`project a: Slice[u8]`](repro/51-project.lsrk) parameter fails to parse.
[Returning a literal](repro/51-return-literal.lsrk) as a slice also fails.
Return an offset and length as in 37, or return the value the caller needs.

[`return &values[i]` with result type `&u32`](repro/69-element-reference.lsrk)
gets LSR0005. Keep the index and recheck it against the live storage,
or copy the element. This example uses zero for an absent element.
Use a separate status if zero is a valid answer and absence matters.

```
fn first_byte(a: Slice[u8]) -> u8:
	if a.len==0: return 0
	return a[0]
fn at(values: Slice[u32], i: u32) -> u32:
	if i>=values.len: return 0
	return values[i]
pub fn test_at() -> bool:
	var v: FixedArray[u32, 2]=fixed_new()
	v[1]=7
	return first_byte(b"yes")==121 and at(values: v.as_slice(), i: 1)==7
```

### 52, 76. Arena allocation in a loop and refusal

Declaring [`var dst: Arena[u8]=arena_new(0)` inside a loop](repro/52-loop-arena.lsrk)
gets LSR1005. Allocate and consume the arena in one call per iteration.
[`if not a.push(1): fail 1`](repro/76-fail.lsrk) fails to parse.
Return the result of the push or return a status explicitly.

```
fn one() -> bool:
	var dst: Arena[u8]=arena_new(0)
	return dst.push(1)
pub fn test_per_step() -> bool:
	facets no_gc, fuel
	for i in 0..<3:
		if not one(): return false
	return true
```

### 55, 57. Literal receivers and choosing a view

[`b"spritesanother".tail(0)`](repro/55-literal-tail.lsrk) gets LSR0107.
Bind the literal to a local before calling a method.
[`var text=a` followed by `text=b`](repro/57-rebind-view.lsrk) gets
LSR1013 for slice inputs. Branch before using the view or carry
offsets into the backing storage.

```
fn choose(a,b: Slice[u8], pick: bool) -> u32:
	if pick: return b.len
	return a.len
pub fn test_choose() -> bool:
	let raw=b"abc"
	return choose(a: raw.take(1), b: raw, pick: true)==3
```

### 59. A repeated row copy on wasm32

With Clang and LLD 18.1.3, returning
[`Twice(a: r, ok: true, b: r)`](repro/59-row-copy.lsrk) with a 72-byte
row gets `undefined symbol: memmove`. On a target that supports bulk
memory, use the layout wrapper to pass `-mbulk-memory`. From
`examples/exact3/feedback/` run

    LASER_WASM_CC="$PWD/../layout/api/oracle/wasm-cc.sh" LA_WASM_CLANG=clang-18 \
      laser build repro/59-row-copy.lsrk --target=wasm32 --release --lean -o "$OUT/copy.wasm"

Clang 21.1.8 and 22.1.2 link this example without the wrapper.

### 61. Code units

[`Slice[u16]`](repro/61-short-slice.lsrk) gets LSR0101. Pass two bytes
per unit with a declared byte order. This reader takes little-endian
input and returns 65536 for a short input, outside the code unit range.

```
fn first_unit(bytes: Slice[u8]) -> u32:
	if bytes.len<2: return 65536
	return as_u32(bytes[0])+(as_u32(bytes[1])<<8)
pub fn test_unit() -> bool:
	return first_unit(b"AB")==16961 and first_unit(b"A")==65536
```

### 64. Nested sums at a foreign boundary

Exporting [`Position` with `axis: Axis`](repro/64-nested-sum.lsrk),
where `Axis` is a sum, gets `nested outcome has no checked foreign mirror`.
Use a numeric tag at the boundary. Check it before selecting a case.

```
record Position:
	axis: u32
	value: u32
@export_abi
pub fn valid(p: Position) -> bool:
	return p.axis<2
pub fn test_axis() -> bool:
	return valid(Position(axis: 1, value: 7)) and not valid(Position(axis: 2, value: 7))
```

### 65, 72. Weak handles and stored callbacks

[`owner: Weak[u64]`](repro/65-weak-handle.lsrk) gets LSR0101.
The host keeps the weak reference, performs the upgrade and returns
a status. Use the request and completion pattern in 17. Hold the strong
reference for the duration of the operation and release it in the host.

A record field [`encode: fn(u32) -> bool`](repro/72-callable-field.lsrk)
gets `expected one typed field per line`. Store a `CbOp` tag for a
closed set of choices (15). For a host callback, keep the function in
the host and pass a checked slot number with the request (17).

### 67. A checked read in a contract

[`requires words.len>0 and words[0]>0`](repro/67-header-contract.lsrk)
gets LSR0107. Keep scalar preconditions in the contract. Guard the
element read in the body and report a bad header to the caller.

```
fn word(words: Slice[u32]) -> bool:
	if words.len==0: return false
	return words[0]>0
pub fn test_word() -> bool:
	var a: FixedArray[u32, 1]=fixed_new()
	if word(a.as_slice()): return false
	a[0]=1
	return word(a.as_slice()) and not word(a.as_slice().take(0))
```

### 68. A counter shared by owners

[`var cp_entries: u64=0` at file scope](repro/68-shared-counter.lsrk)
gets `expected fn or pub fn`. For a test observer that spans several
owners, publish a per-call count and carry the total in the test driver.
Pass the running total explicitly when K computes the new total.

```
@export_abi
pub fn count(total: u64, n: u64) -> u64:
	return total+n
pub fn test_count() -> bool:
	let first=count(total: 0, n: 2)
	return count(total: first, n: 1)==3
```

### 70. Writing an indexed row field

[`rows[c.slot].next=2`](repro/70-indexed-field.lsrk) and
[`rows[slot].next=c.slot+1`](repro/70-field-value.lsrk) are refused.
Bind the index, check it, then bind the new value before the store.

```
record Cell:
	next: u32
record Cursor:
	slot: u32
fn set(edit rows: Slice[Cell], c: Cursor) -> bool:
	let slot=c.slot
	if slot>=rows.len: return false
	let value=c.slot+1
	rows[slot].next=value
	return rows[slot].next==value
@export_abi
pub fn update(edit rows: Slice[Cell], slot: u32) -> bool:
	return set(edit rows:, c: Cursor(slot:))
```

### 71. Editing a field through a helper

[`clear(edit n: c.total)`](repro/71-edit-field.lsrk) gets LSR1003.
Copy the field to a writable local, pass that local, then commit the
result. If the helper can refuse, check its result before committing.

```
record Counts:
	total: u32
fn clear(edit n: u32) -> unit:
	n=0
	return
pub fn test_reset() -> bool:
	var c=Counts(total: 3)
	var n=c.total
	clear(edit n:)
	c.total=n
	return c.total==0
```

### 73, 74. Bounds in a proof

With `certify no_trap, bounds_eliminated`, Lean cannot use
[`name.len==4 and name.eq_at(0,b"word")`](repro/73-length-guard.lsrk)
to prove the read, or [`keys[x&15]`](repro/74-mask.lsrk) to prove the
index into sixteen elements. Use a separate length branch and a
guard on the computed index.

```
pub fn four(name: Slice[u8]) -> bool:
	facets no_gc
	certify no_trap, bounds_eliminated
	if name.len==4: return name.eq_at(0,b"word")
	return false
pub fn read(x: u32) -> u32:
	facets no_gc
	certify no_trap, bounds_eliminated
	var keys: FixedArray[u32, 16]=fixed_new()
	let i=x&15
	if i>=16: return 0
	return keys[i]
pub fn test_bounds() -> bool:
	return four(b"word") and not four(b"wor") and read(31)==0
```

### 75. Lend a mutable prefix

[`a.take_mut(4)`](repro/75-fixed-prefix.lsrk) on a fixed byte array gets
LSR0107. Borrow the slice first. The local record array restriction in
18 still applies.

```
pub fn test_cap() -> bool:
	var a: FixedArray[u8, 8]=fixed_new()
	let v=a.as_mut_slice().take_mut(4)
	return v.len==4
```

### 77. Record constructors

Splitting [`Point(x: 0, y: 0)`](repro/77-constructor.lsrk) at the comma
gets `close delimiters on the same line`. Bind long field expressions to
locals and keep the constructor on one line.

```
record Point:
	x: u32
	y: u32
fn origin() -> Point:
	return Point(x: 0, y: 0)
pub fn test_origin() -> bool:
	let p=origin()
	return p.x==0 and p.y==0
```

### 78. Test imports

Importing `test_one` into [a root that only returns true](repro/78-root/app.lsrk)
gets LSR0202. Remove the import or call the provider and check its result.
For this graph, keep `from "provider.lsrk" import test_one` and make
the body of `test_root` read `return test_one()`.

### 81. Guard a wide index or extent before narrowing

A [`u64` subscript](repro/81-wide-index.lsrk) or
[`bytes.tail(n)` with `n: u64`](repro/81-wide-extent.lsrk) gets LSR0105 even after a range
check. The message is ``storage index or extent: expected `u32`, found `u64` ``.
Compare in `u64` first as in [the archive](../session/archive/repro/wide_loan.lsrk).
An index must be below the length. An extent
can equal it. Narrowing first can turn 4,294,967,296 into zero.

```
pub fn at(bytes: Slice[u8], index: u64) -> u8:
	if index>=as_u64(bytes.len): return 0
	return bytes[as_u32(index)]
pub fn rest(bytes: Slice[u8], n: u64) -> u32:
	if n>as_u64(bytes.len): return 0
	return bytes.tail(as_u32(n)).len
pub fn test_byte() -> bool:
	return at(b"ab", 1)==98 and at(b"ab", 4294967296)==0 and rest(b"ab", 1)==1 and rest(b"ab", 4294967297)==0
```

## Moving storage into K

Start with one operation. The [Rust comparison](examples/adapter/check.rs)
owns a `Vec<Row>` and a `HashMap<u32, Row>`. Both hold keys 2, 6, 10 and
14 with values 10 through 13. Change the value at 6 to 99 and look up
a key. Copy either directory below to get a complete K implementation.
Run `python3 examples/check.py` from `feedback/` to test both and the adapter.

These examples rebuild four rows per call so the same code works on
wasm32. In a batch, create the arena once outside the loop and lend it
to each operation. For persistent native state see 25. Measure growth,
ordering, refusal and lifetime against the real port before marking a
coverage row complete.

### Sorted rows

[store/collection](../store/collection/research.md) uses a sorted directory
for pending writes. For a small sorted lookup, replace
`rows.binary_search_by_key(&key, |r| r.key)` and `rows[at].value = 99`
with [rows.lsrk](examples/sorted/rows.lsrk) and [app.lsrk](examples/sorted/app.lsrk).

```text
from "rows.lsrk" import Row, append, lower
```

The caller owns `var rows: Arena[Row]=arena_new(0)`. The sibling
borrows it to append strictly increasing keys. Test each push. `lower`
returns the first possible position, including `rows.len` after the last
row. For a key already inserted, write `rows[at]=Row(key: 6, value: 99)`.
For a query test `i==rows.len or rows.at(i).key!=key` before using the
value. The empty case and a duplicate append are in `test_sorted`.

### A table with linear probing

For a bounded map whose caller needs no iteration order, copy
[table/rows.lsrk](examples/table/rows.lsrk) and
[table/app.lsrk](examples/table/app.lsrk). Replace
`map.get_mut(&6).unwrap().value = 99` with
`put(edit slots:, row: Row(key: 6, value: 99))` and check its result.

`Slot` holds a presence flag and a row. This leaves key zero available.
The arena starts with four empty slots. All four example keys hash to
slot 2, so insertion visits 2, 3, 0 and 1. A lookup stops on an empty
slot, a match or one complete circuit. Even when full, the table accepts
an update. An absent fifth key returns false. There is no deletion.
Clearing a slot in the middle of a collision chain would hide later keys.

### A choice made now or saved for later

[web/modes](../web/modes/research.md) has a closed visitor. The
[small Rust example](examples/choice/check.rs) selects between two
`&dyn Fn(u32) -> u32` bodies. In [K](examples/choice/app.lsrk) a caller
that knows the operation writes `apply(3, square)`. To queue the choice,
store `Job(arg: 3, rule: Rule.Square)`. At execution `match rule:` chooses
one named body. The check compares both choices on 0, 1, 3 and 65535.
The checked products fit on this domain. See 15 for an editable visitor.

### What the adapter checks

The [adapter](examples/adapter/adapter.rs) converts a host index to
`u32`, calls `laser_lookup` and checks the status before reading its
answer. Zero encodes absence. A value plus one fits in `u64` even at
`u32::MAX`. The all-ones word signals refusal. Only the comparison builds
the Rust collections. The adapter holds no rows and performs no search.

For each library the native comparison and [wasm caller](examples/adapter/lookup.cjs)
check 0 through 19 and `u32::MAX`. Equality alone misses a Rust fallback.
The [fault test](examples/adapter/check.py) also links the adapter against
[a second K implementation](examples/adapter/probe.lsrk) that returns
the key itself, including for a missing key. The same adapter must now
return `Some(0)` for zero. One scratch copy skips K and computes the
Rust answer. Another calls K and overwrites its answer with Rust's.
Both agree with the original reference. Both must fail the second
comparison at zero, printing `Rejected skip` and `Rejected replace`.
Compilation errors and unrelated failures never count as detections.
See R9 and R10.

## The Rust side

### R1. cargo 1.100.1 creates no `target/<profile>/deps`

The pinned cargo puts each dependency's rlib under
`target/<profile>/build/<crate>/<hash>/out/`. A script that links an oracle by
listing `release/deps/*.rlib` fails under it, or silently uses a stale
directory left by another toolchain. Make the oracle a Cargo package (a test,
an example or a small binary crate) that depends on the crate under test by
path, so cargo resolves the libraries. Where a script must name the files,
take them from `cargo build --message-format=json` (the `filenames` of each
`compiler-artifact` message).

### R2. `check.sh` runs from a clean clone on either system

The audit runs `check.sh` unedited from a clone with only `~/k-port/env.sh`
sourced, on Linux x86-64 or macOS arm64, whichever the lane did not use. No
absolute path, no lane directory, no `uname` branch that picks a different K
program: one K source for every host. A step that only one system can run
(Core Text, Metal) is skipped by name and recorded as not run.

Two causes account for most failures on a Mac. The Rust workspace sets `lto = "thin"`, so a bare
`rustc` cannot link its `.rlib` files: export `CARGO_PROFILE_RELEASE_LTO=false` in the check. And
`zip(..., strict=True)` needs Python 3.10, where the Macs have 3.9.

### R3. Record what ran, never a literal

`evidence.json`, an identity or pin file and the README take the compiler
commit from `$K_PIN` (also exported as `$LASER_PIN`) and the Rust version from
`rustc --version` at the time of the run. A committed file that names an older
compiler makes the check exit 1 after every stage has passed. After a compiler
update, rerun the check and commit the new evidence.

### R4. NaN bits are not an oracle

Rust folds a constant expression to a NaN whose sign can differ from the one
the same expression gives at run time, and x86-64 and arm64 differ in the
sign and payload of a NaN made from non-NaN operands. Compare a NaN result by
class (both NaN), and say so in the README. Every other value is compared bit
for bit, signed zeros included.

### R5. A guard needs a test on each side of it

The mutation that survives most often is a boundary (`<=` against `<`), a
refusal dropped, or a table entry exchanged, in a function the vectors reach
only in the middle of its range. For each comparison in a refusal or a clamp,
one vector at the boundary and one just past it, in the K replay itself and
not only in the native comparison with Rust. `kmutate` finds them.

### R6. One coverage row per Rust file in the whole port

In a crate split into groups, a file is listed in its group's `coverage.csv`
and nowhere else. The lead's table lists only the files of the groups the
lead ported itself.

### R7. Tables that mirror Rust's Unicode data come from the pinned toolchain

`char::escape_debug` (and so `{:?}` of a string), case mapping, `is_alphabetic`,
`is_whitespace` and the grapheme tables change with the Unicode version of the
toolchain. Rust 1.100.1 carries Unicode 18; a table taken from 1.93 to 1.97
differs for about thirteen thousand scalars. Generate the table from the pinned
toolchain inside the check, compare the committed K table with it for every
scalar value, and use the shared tables in `examples/exact3/base/` where one
exists.

### R8. Platform math comes from `examples/exact3/base/libm/`

Where the Rust calls `f32`/`f64` methods that `std` takes from the platform C
library (`sin`, `cos`, `tan`, `acos`, `atan2`, `exp`, `ln`, `powf`, `hypot`,
`cbrt`, `sinh` and the rest), K calls the shared port in
`examples/exact3/base/libm/` (`trig.lsrk`, `roots.lsrk`, `power.lsrk`,
`logarithm.lsrk`, `elementary.lsrk`, `single.lsrk` for `f32`): 76 functions,
bit for bit what the `libm` crate 0.2.16 computes. Copy the files you need,
unchanged, as `base/ADOPT.md` says; do not keep a private `sin` or write
`sqrt(x*x+y*y)` for `hypot`.

The check then has two comparisons. Against Rust linked to the `libm` crate (a
small Cargo package in `oracle/` that depends on `libm = "=0.2.16"` and calls
`libm::sin` where the crate calls `f64::sin`) K agrees on every input, and
that is the differential evidence. Against Rust with the platform library the
check records how many inputs differ and by how much on the machine it runs
on; that count is a property of the platform, not a K defect, and expected
values are never taken from it.

### R9. The check fails when K is skipped

A check that still passes when the adapter returns without calling K proves
nothing about K. Seed this fault in every port. Make each adapter entry
return early, or return the Rust answer, and require the check to fail.
A test counts only when it calls the K function and compares the result
with what the unmodified Rust returns.

### R10. A serde derive in the adapter is Rust doing the work

`#[derive(Deserialize)]` or `Serialize` on a type the adapter decodes or
encodes means Rust parses, validates and reports errors for that type. Decode
and encode in K through the shared JSON and TOML ports under
`examples/exact3/base/`, or mark the row partial and name the types Rust still
owns. The same holds for sockets, threads, clocks and file calls kept in an
adapter: say in the row what Rust owns.

### R11. A parser or decoder is compared on generated inputs, not only on fixed vectors

A port of anything that reads text or bytes runs,
inside its check, a generator that composes the constructs of its grammar
(nesting, line breaks inside spans, empty and maximum-length parts, invalid
UTF-8, lone control characters, every tag byte) and compares K with Rust on at
least a million inputs per entry point, results and refusals alike. Keep the
generator seeded and print the first differing input.

### R12. Refusals, panics and limits are results

Where Rust returns an error, K returns the same error, with the same text
where the text is public. Where Rust answers, K does not panic, trap or
refuse. Check workspace limits, deep nesting, indices near 2^32 and
tables that grow quadratically. A test that pins such a difference as
`should_panic` records the defect and does not excuse it. A count the check
asserts (tests run, files read) is taken from the run on the host and never
written as a literal.

### R13. A vendored copy of `base` is the newest snapshot, byte for byte

An older `text.lsrk` can lower-case, upper-case or escape scalars
differently from Rust. Compare the actual bytes of each vendored file
with the published snapshots. `$KPORT/STALE-BASE.tsv` lists directories, files
and matching snapshots. Find your directory in it.

Refresh by copying the files of the newest directory under
`examples/exact3/base/snapshot/` on `origin/port/exact3` over your vendored
ones, then rebuild and rerun your whole check and regenerate vectors and
evidence: results can change. `examples/exact3/base/ADOPT.md` says what each
snapshot changed. Make `check.sh` compare every vendored base file with the
published snapshots, print the snapshot it equals, and fail when a file
equals none: an edited copy of shared code is a private fork. Move such an
edit into a file of your own, or ask the base lane for it in `BLOCKERS.md`.
At the freeze every vendored copy equals the newest snapshot.
