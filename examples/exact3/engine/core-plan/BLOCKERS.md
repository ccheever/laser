# engine/core-plan

## Unmodified Exact3 census

Run `cargo test --locked --offline -p exact-core-plan --test census` at
fa6a2bcc with EXACT_CORE_PLAN_CENSUS_OUTPUT pointing at a separate
scratch file. Stock stops at tests/census.rs:344 with
`census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger`.
The oracle sees 83 apps and 103 plans. The checked-in census.tsv has
81 and 101. The extra rows are frame and web-fixture/routes/appearance. Both
contain app.contract in the pinned workspace. The apple-appearance row
adds scroll margin left and scroll padding left and right. This prevents
rung 3 even with every index case passing. No test or ledger edits.

## Persistent storage on wasm32

geometry.rs SizeIndex needs a mutable height tree across calls.

```
owner CpStore:
	data: Arena[u32]=arena_new(0)

	fn add(x: u32) -> bool:
		facets no_gc
		return data.push(x)
```

`laser build alone.lsrk --owner CpStore --release --lean --target=wasm32 -o alone.wasm`
prints `--target requires standalone check, verify, build or native test`.
Even a local arena, compiled with the same flags without --owner, fails.

```
pub fn cp_alloc(x: u32) -> bool:
	facets no_gc
	var a: Arena[u32]=arena_new(0)
	return a.push(x)
```

First diagnostic at dc92ac9b:

```
wasm32 clang failed (exit status: 1):
<stdin>:1302:5: error: use of undeclared identifier 'LaserArena'
 1302 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |     ^
```

Need a freestanding retained arena with explicit memory ownership.
Build the owner natively and exercise the standalone numeric code in Wasm.

## Shared record signatures

geometry.rs passes MeasurementToken by value to set_measured_height_at.
With these three siblings, `laser check client.lsrk` reports

```
client.lsrk:   [LSR0203] Error line 2:1 (31..67): public symbol provider.cp_first cannot be imported into K because argument 1 is neither a scalar nor a slice
    hint: Keep the call in its defining module or expose a scalar result with scalar or slice arguments.
```

```
// pair.lsrk
pub record CpPair:
	epoch: u64
	generation: u64
// provider.lsrk
from "pair.lsrk" import CpPair
pub fn cp_first(token: CpPair) -> u64:
	facets no_gc
	return token.epoch
// client.lsrk
from "pair.lsrk" import CpPair
from "provider.lsrk" import cp_first
pub fn cp_run(x: u64) -> u64:
	facets no_gc
	return cp_first(CpPair(epoch: x, generation: 1))
```

Keep the integer record declaration imported in units.lsrk, pass both
words through the scalar API and join private owner routines.

## Test-only entry counts

work.rs puts an ENTRIES Cell in thread_local! and accumulates reads
across distinct SizeIndex instances in one test thread. A file-level
mutable value cannot express that lifetime. For example,

```
var cp_entries: u64=0

pub fn cp_count(n: u64) -> u64:
	facets no_gc
	cp_entries+=n
	return cp_entries
```

`laser check counter.lsrk` reports
`counter.lsrk: K line 1: expected fn or pub fn`.
Separate owners have separate counters. An explicit observation context
shared by multiple owner calls would permit test-only aggregation in K.
K computes per-call counts in message word 9. The Rust test adapter
accumulates this word in its thread-local observer. This leaves work.rs
partial, including the distinct clone and slice accounting.

## Friction

* Wanted `nodes[s.start+p].bits=f64_to_bits(...)`. Got
  `invalid assignment target`, then `use a simple index and bind the new field value before assignment`.
  Bound the index and updated a local node before writing the row.
* Wanted `while undo.len!=0` with `nodes[entry.at]=entry.old`. Verify
  reported ``Lean Checker rejected function `cp_index_rollback` cutpoints or acyclicity check (entire function mask revoked fail-closed)``.
  Used a positive guard and bound the last index and destination first.
* Wanted `--wasm-export test_cp_units`. Got
  `wasm-ld-18: error: symbol exported via --export not found: test_cp_units`.
  Used the default exports and called laser_test_cp_units.
* Wanted a single copy loop inside compaction, with
  `for j in 0..<row.count` and `if not scratch.push(bytes.at(row.first+j)): return false`.
  Got ``Lean Checker rejected function `cp_index_pack` cutpoints or acyclicity check (entire function mask revoked fail-closed)``.
  Bound the end to a local, split key copying and relocation into separate
  calls and passed the full verifier.
* Wanted `edit dst: dst.as_mut_slice().take(keys.len)` for a short output.
  Got the following errors.

  ```
  [LSR0105] argument `dst` of `cp_size_index_order`: expected `MutSlice[u8]`, found `Slice[u8]`
  [LSR1003] aliasing conflict on `dst`: cannot acquire Shared access while Exclusive lock (from 57918..57939) is active (Law 1)
  ```

  Borrowed the whole array with `edit dst: dst.as_mut_slice()`, checked
  capacity and filled just the requested prefix.
