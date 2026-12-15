# Compiler feedback

The open target limitation is Wasm support for persistent owners.
The other items describe workarounds used on native.

## Friction

### Compiler update 9d7587d8

The local arena example below now builds for wasm32 (657 bytes). I also
built the solver functions with a local arena test and ran the pushed
crossing cases in Node. The Queue owner still fails with
`--target requires check, verify, build or native test on a source file`.
I would like to export the same persistent session on wasm32 as on native.

### Compiler update 2f0700f0

I reran the three Wasm reproducers below. The checked u64 product now
builds (896 bytes). The small Queue owner still fails with
`--target requires check, verify, build or native test on a source file`.
The standalone arena still reports
`error: use of undeclared identifier 'LaserArena'`. I would like to use
the same arena and owner declarations on native and Wasm.

### Compiler update 378c10b8

The signed write example below now builds and Lean approves its single
site. Update 2 also supports immutable field bounds. The unresolved
floor example now fails with ``[LSR0102] unknown K function `floor_f64` ``.
The original diagnostics below are historical. The same check identified
three calls to la_graph_pair in the graph join. I included the vendored
graph/lifetime.lsrk definitions. A packed-key regression covers the call.

The first native replay probe reported
`native K build: Lean certification failed; probe.lc_replay (function 247): Lean cutpoint check failed. Function not proved.`
I replaced nested counted loops in oracle/replay.lsrk with explicit
indices, increments and breaks in while loops. I would like to keep
the nested ranges over these variable-length records. The test also
needed `let _=lc_choose(...)` for a void result. A bare call reported
`native K build: K line 5459: use an explicit return, binding or assignment`.
I would like to call a void function as a statement.

I reran the minimal owner, arena and checked-product Wasm builds on
378c10b8. All three diagnostics below reproduced on that revision.

The shared layout contract contains nested values. For example
`record LaColumnStyle` contains a LaOptionalUnit. Joining preserves the
types. I would like to import them and pass them between sibling modules.

### Signed 64-bit write loan
Rust Tracks::new returns wide counts and advance. I wanted an editable
signed output. The minimal edit.lsrk below passes the front end but
`laser build edit.lsrk --release --lean --static-lib libedit.a` gives

```
@export_abi
fn lc_write(edit data: Slice[i64]) -> bool:
	facets no_gc
	if data.len<1: return false
	data[0]=1
	return true
clang failed (exit status: 1):
<stdin>:1306:27: error: read-only variable is not assignable
 1306 |     l_0.ptr[(size_t)(0u)] = INT64_C(1);
      |     ~~~~~~~~~~~~~~~~~~~~~ ^
1 error generated.
```

The track calculation uses unsigned output since the three quantities are nonnegative.

### Loop bounds
`for i in 0..<f.n:` in lc_stacked and related scans passed check but
verify reported {"fn":"lc_stacked","fn_id":65,"kind":"cutpoint"} and
ok false. Changing it to `let count=f.n` then `for i in 0..<count:`
passed Lean. Direct immutable field bounds would avoid these locals.

### Record construction
Splitting the projection constructor after a comma gave
`columns.lsrk: K line 1832: close delimiters on the same line`.
I used one long constructor. I would prefer one field per line.

### C keyword in a record
`record LcFrame:` with the field `inline: i32` passed K verification
and failed native emission with `error: type name does not allow function specifier to be specified` at `int32_t inline;`. Renamed to inner_width.
Escaping C field names would let the K use the Rust name.

### An unresolved floor call
In Gap::sum I initially wrote `let integral=floor_f64(rest)`. Check,
verify and the native build succeeded. The two gap tests failed with
`left: 3 right: 130` and `left: 1 right: 2147483647`. The available
builtins omit floor and f64_to_u64_sat. Used lc_floor and split the
unsigned conversion at 2^63. I'd like an unknown function error.

### Wasm owner and arena (original diagnostics)

Columns owns variable-length vectors of retained cuts, pieces and stack
frames in Rust. K can do that natively. I want the same owner ABI and
allocation on wasm32. The compiler rejects the combination
`laser build columns.lsrk --target=wasm32 --owner LcSolver --release --lean -o owner.wasm`.

```
--target requires standalone check, verify, build or native test
```

Before update 4, even without an owner, `laser build mini.lsrk --target=wasm32 --release --lean -o mini.wasm` on

```
@export_abi
fn lc_mini(x: u32) -> bool:
	facets no_gc, fuel
	var a: Arena[u32]=arena_new(0)
	return a.push(x)
wasm32 clang failed (exit status: 1):
<stdin>:1309:5: error: use of undeclared identifier 'LaserArena'
 1309 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |     ^
```

I split off the scalar and slice exports. The full solver stays native.
For the u64 track product and bounded i32 by u16 intrinsic size products,
the checked `*` caused `undefined symbol: __multi3` on wasm32. Used `*%`
with proofs of the bounds in source. I would like checked products on Wasm.

### Nested field edits

In a private continuation test, assigning
`cut.stop.at=lc_break(node: f.node,ordinal: LC_NONE,forced: false)`
gave `branches.lsrk: K line 4542: invalid assignment target`.
I used `var stop=cut.stop`, assigned `stop.at`, then `cut.stop=stop`.
Direct writes to a field inside an owned record would also help with
LaBaselines.first in the frame publisher.

### Minimal owner target failure

`laser build arena-owner.lsrk --target=wasm32 --owner Queue --release --lean -o queue.wasm`

```
owner Queue:
	rows: Arena[u32]=arena_new(0)
	fn add(x: u32) -> bool:
		facets no_gc
		return rows.push(x)

--target requires standalone check, verify, build or native test
```

### Minimal checked product failure (resolved in update 3)

`laser build product.lsrk --target=wasm32 --release --lean -o product.wasm`

```
@export_abi
fn lc_product(x,y: u64) -> u64:
	facets no_gc
	return x*y

wasm32 clang failed (exit status: 1):
wasm-ld-18: error: $LANE_ROOT/scratch/--6fb97a.o: undefined symbol: __multi3
clang: error: linker command failed with exit code 1 (use -v to see invocation)
```

### Minimal unrecognized floor call

`laser test unknown.lsrk`

```
fn test_lc_floor_builtin() -> bool:
	facets no_gc
	return floor_f64(3.75)==3.0

  FAIL test_lc_floor_builtin: pilot=Err("Trap(Unsupported(\"binary operand type mismatch\"))") arm1=`test_lc_floor_builtin 0 0` arm2=`test_lc_floor_builtin 0 0`
3-arm parity test unknown.lsrk: 0/1 passed (Native -O3 == ASan/UBSan == Pilot) in 473.08 ms
```
