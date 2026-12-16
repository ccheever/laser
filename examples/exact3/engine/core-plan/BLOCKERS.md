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
At dc92ac9b even a local arena without --owner failed.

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
At 9d7587d8 the owner command still fails with
`--target requires check, verify, build or native test on a source file`.
Internal arenas now work. All 34 index and 181 session tests pass in
Node with a new set of local fields at each test entry.

## Shared record signatures at 378c10b8, resolved at 2f0700f0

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
K computes per-call counts in message word 9. Op 52 now accumulates
these charges in a dedicated K owner. Rust only binds the handle to
the test thread. Both threads in the native probe matched the Rust
counter. Remaining gaps include work on some rejected operations.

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

* The action projection originally used `project: bool` and
  `var out: FixedArray[u64,6]=fixed_new()`. Both names are reserved.
  The compiler gave `[LSR0002] expected parameter name` and
  `[LSR0002] expected binding name`. Used `collect` and `stores`.
  A mutable prefix of stores also yielded the LSR0105 and cascading
  LSR1003 diagnostics above. A separate five-word array and a six-word
  one exercise refusal and retry. A mutable prefix loan that ends
  at the call would allow the same backing storage for both attempts.

### Import retest at 2f0700f0

The pair, provider and caller examples below use the same layouts
as the original experiment. Pair now checks on its own. Both take and
returning passed native parity with an appended test comparing cp_run(7)
with 7. The portable build also passed in Node. The full graph now
exchanges 90 different records by value on both targets.

The loan example still fails LSR0203 on cp_put and LSR0102 at its
call. The owned example still fails with the standalone native module
diagnostic. These two examples below reproduce the remaining joins.

The provider also demonstrates a separate wasm32 obstacle. Even
when only cp_take is imported, building take.lsrk with
`--release --lean --target=wasm32 -o take.wasm` reports
`unit1.c:1326:23: error: unknown type name 'LaserArena'` for
`uint32_t laser_cp_put(LaserArena * l_0, bool *out_ret);`.
Removing the unreferenced cp_put declaration and body from this
scratch provider allowed both callers to build, certify 1/1 site
and pass in Node. I would like to import pure record operations
from a library that also contains native storage operations.

### Cases still requiring a join at 378c10b8

All examples below use this sibling `pair.lsrk`.

```
pub record CpPair:
	value: u32
```

With this provider in `provider.lsrk`, the declarations import. Three
calls below do not. SizeIndex needs these capabilities for token input,
token output and tree loans.

```
from "pair.lsrk" import CpPair
pub fn cp_take(p: CpPair) -> u32:
	facets no_gc
	return p.value
pub fn cp_pair(x: u32) -> CpPair:
	facets no_gc
	return CpPair(value: x)
pub fn cp_put(edit a: Arena[u32]) -> bool:
	facets no_gc
	return a.push(1)
```

`laser check take.lsrk`

```
from "pair.lsrk" import CpPair
from "provider.lsrk" import cp_take
pub fn cp_run(x: u32) -> u32:
	facets no_gc
	return cp_take(CpPair(value: x))
```

```
[LSR0203] Error line 2:1 (31..66): public symbol provider.cp_take cannot be imported into K because argument 1 is neither a scalar nor a slice
```

`laser check returning.lsrk`

```
from "pair.lsrk" import CpPair
from "provider.lsrk" import cp_pair
pub fn cp_run(x: u32) -> u32:
	facets no_gc
	let p=cp_pair(x)
	return p.value
```

```
[LSR0203] Error line 2:1 (31..66): public symbol provider.cp_pair cannot be imported into K because its result is not scalar
```

`laser check loan.lsrk`

```
from "provider.lsrk" import cp_put
pub fn cp_run(x: u32) -> bool:
	facets no_gc
	var a: Arena[u32]=arena_new(0)
	return cp_put(edit a:)
```

```
[LSR0203] Error line 1:1 (0..34): public symbol provider.cp_put cannot be imported into K because argument 1 is neither a scalar nor a slice
```

Use a scalar or slice API, or join the actual helper. The compiler also
reports LSR0102 on each unresolved call.

The first standalone restriction concerns portable scalar tests like
the geometry validators. `laser test portable.lsrk` passes 1/1 but
`laser build portable.lsrk --release --lean --target=wasm32 -o portable.wasm`
prints `--target requires a standalone K or Beam source file`.

```
from "pair.lsrk" import CpPair
pub fn test_cp_pair() -> bool:
	facets no_gc
	let p=CpPair(value: 7)
	return p.value==7
```

The other affects the persistent SizeIndex owner.
`laser build owned.lsrk --release --lean --owner CpOwner --emit-abi abi`
prints `experimental native options require a standalone native K module with --emit-abi`.

```
from "pair.lsrk" import CpPair
owner CpOwner:
	p: CpPair=CpPair(value: 0)

	fn get() -> u32:
		facets no_gc
		return p.value
```

Supply the schema once inside the standalone build input for these two
targets. Native helper builds read the one shared file directly.

### Mutated loops and native integration

An index preview saves tree ancestors before replacing a height.
Changing `while p>0` to `while p>=0` in the preview fault set leads to
unbounded undo allocation on the native arms. The initial run was
stopped by PID. The fast mutation commands now set a process CPU
limit. A bounded fuel budget honored across all three test arms would
avoid this difference. The production loop halves a positive integer.

A pair of standalone owner libraries both exported laser_base_scalar
and laser_base_validate. Wanted to link unchanged independent owner
archives. Passing `--symbol-prefix cp_CpSession_` and a different prefix
for every owner permits an all-members native link.

### Session dependencies

The pinned upstream census still stops rung 3. At 95645d51d six groups
added production fragments and display supplied its interface.
None yet provides a complete mounted session dependency. Admitted plans, route and column links, the
mounted graph and layout turn, clocks, tabs, windows and data are
needed to replace the remaining linked Rust paths. The native session
experiment owns the independently testable operations described in
session/README.md. K still needs a shared full-graph staging path to
replace the integrated settlement. The local conversion of modal
dimensions depends on exact-core Constraints::from_points.

### Clock harness

The per-group check at 95645d51d fails with LSR0102 on base_floor and
base_validate at lines 710 and 755 of clocks.lsrk. The lead join passes
with snapshot 005 math, snapshot 004 UTF-8 and the number helpers.
The group owns its standalone script. See LEAD-NOTES.md.

### Native harness

At 95645d51d the native check asks rustc to create an executable named
words in the same directory as the ABI directory called words. It
reports `error: the generated executable for the input file "$PORT/oracle/words.rs" conflicts with the existing directory "words"`.
The isolated slice passed and the full pinned Rust harvest produced
the expected 113 rows when compiled to scan_words. Asked the group
writer to change the executable name in LEAD-NOTES.md.

### Replay cutpoint and retained owner storage

Two additional local preview arenas in the general byte-frame
interpreter passed all three arms but verify reported
`[LEAN_CUTPOINT_FAIL] cp_trace ... Lean Checker rejected function
cp_trace cutpoints or acyclicity check (entire function mask revoked fail-closed)`.
Moving the two calls to a helper still failed. A generated sequence of
calls outside the main loop passed the full verifier.

The cost test for a single revision failed at phases.rs:158 with
`156072 bytes at one row` on the third overlay. The limit is 155000.
The generated native CpSession storage grew by 1072 bytes when one
empty root arena was added. An owner with fewer persistent arena
descriptors can still retain independent sequences in a single
allocation. See session/research.md for sizes and the compact layout.

### Paint Cargo artifact reuse

At 9a723f226 the combined run reached both adapted Cargo tests but
neither compiled. Both report engine/core-plan/src/lib.rs:470:52,
`error: couldn't find file .../out/paint_ffi.rs`. The output directory
for the plan still contains clocks.rs. See LEAD-NOTES.md for the two
paths and the request to isolate the adapted target.

Running the 9a723f226 adapted paint census with an isolated target
instead produced E0432 at paint_field.rs:41, unresolved import
crate::paint_ffi in the build script. The newer adapter now declares
the module there too.

With aa1a78cb3 in an isolated target the adapted paint census builds.
Its candidate matches the failing stock census byte for byte. The
request for target isolation remains open for the full check.

### Rust 2024 parameter in owner bindings at 2f0700f0

An owner build of the vendored regions table fails on cr_node,
cr_sites_mount, cr_control_id and cr_target. Reproduce in gen.lsrk

```k
@export_abi
pub fn cp_generation(gen: u32) -> u32:
	return gen

owner CpTest:
	count: u32=0

	fn add(x: u32) -> u32:
		count=x
		return count
```

```sh
"$LASER" build gen.lsrk --release --lean --owner CpTest --emit-abi abi --static-lib abi/libgen.a
```

The generated gen.rs fails at 48:32 with
`expected identifier, found reserved keyword \`gen\``.
The generated parameter is `gen: u32`. The binding needs `r#gen`
at declarations and argument sites. The K above should compile as
written. An independent native library without an owner and
`rustc --edition=2021` on its generated binding succeeded with the
unmodified K declarations. The regions adapter uses this route.

Stripping @export_abi alone from the joined region declarations
still generated the public cr_node parameter gen for both native
owners. The helper build succeeded but both bindings reported 12
errors. Keep cr_handler in the session graph and compile the complete
region provider as a separate prefixed archive. This also lets the
joined check force all objects into one link.

At 9d7587d8 the gen example builds with the exact same command.
The generated Rust binding now names the parameter laser_arg_0.
The keyword issue is resolved.

### Scalar replay loop at 9d7587d8

Adding this case inside cp_session_replay led to
`Lean cutpoint check failed. Function not proved. See loops on K lines 4091, 4103, 4107, 4126, 4129.`
The failure occurred in the full replay loop. This is the relevant
fragment, not a standalone reproducer.

```
var stores: FixedArray[u64,9]=fixed_new()
for i in 0..<stores.len: msg[1+i]=stores[i]
```

I wanted the same bounded copy inside the main decoder. Factoring
the ABI cases into cp_session_abi_trace and using a typed local
`let limit: u32=9` for the range restored verification and all 238
tests. The two changes have not been isolated.

### Fingerprint frame at 9d7587d8

Adding the following branch in cp_trace alongside the per-operation
comparison loops failed verification. The checker identified the
enclosing decoder at line 2511 and loops on 2578, 2590, 2594, 2619,
2630 and 2638. The failure depends on the surrounding harness.

```
if op==53:
	if not cp_trace_fingerprint(s:, nodes:, bytes:, expect: data.tail(pos), n: expected): return step*100+83
	pos+=8*expected
	continue
```

I wanted to keep all comparisons inline. Passing the old comparison
loops to cp_trace_compare and returning the next position proved
the decoder with this branch in place. All fields are still checked.

### Compiler transition during the clocks run

The joined CpSession owner failed with "Lean cutpoint check failed.
Function not proved" at joined_1.base_scale10 (function 201). The
body is the unchanged vendor/base/number.lsrk lines 22–34. The
failure overlapped a toolchain change and has no isolated reproducer.
A new joined build after Update 5 passed all ten steps including the
same loop. I left the shared source and both compiler caches intact.

### Joining providers with different indentation

On 91ed8193 the first route join reported "native K build: K line
1716: mixed indentation. Use one tab or two spaces per level
throughout the file". The core plan uses tabs and core route and
location use spaces. A small input with the same mix follows.

```
fn first() -> u32:
	return 1

pub fn second() -> u32:
  return first()
```

I wanted to import the unmodified declarations directly into the
owner. The join now converts each pair of leading spaces to a tab
in memory. Vendor files remain unchanged. The native owner compiled
and all 301 cases, including the location test, passed on both targets.

### Argument validation and evaluation loops

On 335a4d45 the new action path failed a native owner build with
`session.cp_session_evaluate (function 533): Lean cutpoint check failed. Function not proved.`
The dependent cp_session_values failed as well. A small isolated
two-loop scan passed, including a version with two continue edges.
The smallest change I reproduced in the joined owner is to replace
the call to cp_session_arguments in session/actions.lsrk with

```
	var numbers=count
	if values: numbers=0
	for i in 0..<numbers:
		if not cp_session_finite(args[i]):
			msg[0]=as_u64(i)
			return 10
```

Generate the session owner with oracle/source.py and owner.lsrk
and build with `--release --lean --owner CpSession`. Moving the
store byte copy alone left the error in place. Keeping the argument
loop in a helper too let the owner build. I wanted the short
validation loop beside the count checks, with the remaining runtime
bounds checks retained. This matches workaround 49.

### Compiler 335a4d45 and shared storage

The nested-record and mutable arena import restrictions above are
resolved for ordinary modules. The loan probe in oracle/schema.py
passes on native and wasm32 with a shared CpMeasurementToken arena
and an edited nested record. For --owner a sibling containing only
records and imports is now valid. Importing all 90 names at once
failed LSR0202 for unused imports. Selecting only the referenced
records built both owners. I still need executable siblings here.

```
// public.lsrk
pub fn candidate(id: u32) -> u32:
	return id
```

```
// main.lsrk
from "public.lsrk" import candidate

owner Selection:
	chosen: u32=0

	fn pick(id: u32) -> u32:
		chosen=candidate(id:)
		return chosen
```

`laser build main.lsrk --release --lean --owner Selection --emit-abi abi --static-lib abi/libselection.a`
reported "owner dependencies must contain only public records and imports".
The standalone CpStore example above still fails with --target=wasm32.

The argument-loop issue above was on 335a4d45. The compiler switched
at 19:45 UTC before the first value action build. The initial test
driver on the same pin failed with "trace.cp_session_abi_trace
(function 571), declared on K line 9006: Lean cutpoint check failed.
Function not proved. See loops on K lines 9026, 9042, 9045, 9060,
9065, 9072." The failing driver is in 920e1cf613. Moving only the
value and region traces into helpers preserved every comparison
and certified 4,838 of 7,777 sites.

### Nested records in an owner on 335a4d45

A nested record works in a function, but a persistent owner field
containing it failed. I wanted to keep the callback cursor inside
the session metadata. A separate field on the same owner works.
This reproduces the failure with no other modules.

```lsrk
pub record Cursor:
	slot: u32
	waiting: bool

record Metadata:
	active: bool
	cursor: Cursor

owner Small:
	meta: Metadata=Metadata(active: false, cursor: Cursor(slot: 0, waiting: false))

	fn get() -> u32:
		return meta.cursor.slot
```

`laser build nested.lsrk --release --lean --owner Small --emit-abi mini --static-lib mini/libmini.a`
reported `native K build: unsupported persistent local __ko5_Small_state_meta`.
The original session diagnostic ended in `__ko9_CpSession_state_s`.

### Arena helpers in a wasm32 entry module on 335a4d45

An exported call with a retained arena cannot cross the wasm32 ABI.
This is the documented restriction on the entry module. I wanted to
join a shared module verbatim, keeping its public visibility for
other K modules. The minimal entry below fails when built as a
standalone module with `--release --lean --target=wasm32`.

```lsrk
pub fn cp_timer_open(edit rows: Arena[u64], count: u32) -> bool:
	facets no_gc, fuel
	return rows.push(as_u64(count))
```

The session build reported "Wasm Arena, Pool and Handle values must
stay inside a call. Export a function that operates on caller slices."
Keeping these functions public in the original shared module works
for direct imports. The session join changes the helpers to private
functions and keeps the table inside each trace. The three shared
timer tests passed on native and wasm32.

### Timer table overhead on 335a4d45

Adding `timers: Arena[u64]=arena_new(0)` as a sixth persistent
CpSession arena at ed9663e21f charges the inline storage even on
a plan without timers. The one-row check failed with 155,844
bytes against the 155,000-byte limit. The earlier five-arena
layout held 154,984. I wanted empty storage to be allocated only
after the first push. The revised adapter asks for a separate
CpTimerStore on the first timer request and releases it with
the rest of the session.

### Additional session replay dispatch on 335a4d45

The first style trace added a branch to oracle/replay.lsrk in
the session group, just ahead of the OWNER_SEND fallback.

```lsrk
		else if op==137: answer=cp_style_trace(code: key, edit msg: msg.as_mut_slice())
```

The full decoder reported "trace.cp_session_replay (function 773),
declared on K line 11836: Lean cutpoint check failed. Function
not proved. See loops on K lines 11875, 11887, 11891, 11902."
The failure depends on the surrounding harness. Grouping the
admission, Image, evaluator and style cases in cp_session_loan_trace
preserved all comparisons and passed 402/402 on both targets.

### Journal loop after a producer match on 3214567e

The direct write tests passed native parity but the wasm build
reported `Lean certify gate failed on writes (6 residual site(s)):
cp_write_invoke (function 6) failed Lean cutpoint check`. To
reproduce, replace the call to cp_write_journal inside
shared/writes.lsrk with its original loop, remove the separate
helper and build shared/writes_tests.lsrk with the frozen
types.lsrk alongside the shared modules.

```lsrk
	if ok:
		for i in 0..<lines:
			if not cp_intent_push(edit batch:, edit rows:, kind: 1, key: 0, payload: i+1):
				ok=false
				break
```

I wanted to keep this loop directly after the producer match.
Moving that single loop into cp_write_journal retained the
same refusal and rollback. The three direct tests then passed
native and wasm32 under the Lean gate.

### Editing a nested read set on 3214567e

The settled guard resource set in state/settlement.rs needs
insertion into the inactive bank. With CpGuardSet from
shared/guard_types.lsrk and cp_image_insert from shared/image.lsrk
the attempted call in an edit function was

```k
return cp_image_insert(edit reads: state.next, edit keys: work, id: resource)
```

The compiler issued `[LSR1003] edit argument `reads` of
`cp_image_insert` needs a writable variable`. I wanted to edit that
field directly. The implementation now binds the record to a local,
performs the insertion and writes it back on success. A pre-sized
writable prefix can use take_mut, since take returns a read loan.

### Nested records retained by native owners on 3214567e

The two sets in state/settlement.rs use the published CpGuardSet
with nested CpImageReads. Keeping that record directly in CpSession
reported `native K build: unsupported persistent local __ko9_CpSession_state_settled`.
The reduced bank.lsrk file follows.

```lsrk
pub record Size:
	size: u32

pub record Banks:
	next: Size

owner Book:
	held: Banks=Banks(next: Size(size: 0))

	fn send(n: u32) -> u32:
		facets no_gc
		held=Banks(next: Size(size: n))
		return held.next.size
```

Running `laser build bank.lsrk --release --lean --owner Book --emit-abi abi --static-lib abi/libbank.a`
reported `native K build: unsupported persistent local __ko4_Book_state_held`.
I wanted the same record in storage and the per-message helpers.
The K owner keeps the two arenas and two flags. Each message can
reconstruct CpGuardSet locally from those flags and arena lengths.

### Session replay after adding the guard bank

The decoder loop reached a second cutpoint limit on 3214567e.
The generated source at cefda31e71 reproduced the issue with
`laser build trace.lsrk --release --lean --target=wasm32 -o trace.wasm`.
It reported `wasm32 Lean certify gate failed (7896/11304 sites Lean-certified)`
and `trace.cp_session_replay (function 946), declared on K line 14324: Lean cutpoint check failed. Function not proved. See loops on K lines 14375, 14387, 14391, 14400.`
The loop shape was

```lsrk
		for i in 0..<a:
			msg[i]=data.read_u64_le(pos)
			pos+=8
```

This depends on the surrounding owner and decoder. I wanted to
read the payload and message and check the response inline.
Separate bounded cp_trace_decode and cp_trace_compare helpers
retain all typed reads and reply comparisons. The same 482 tests
then passed on wasm32, with 8,302/11,312 sites certified.

### Additional session arenas on 3214567e

The inline allocation discussed above also affected the session.
The minimal pattern inside the native owner is

```lsrk
	live: Arena[u64]=arena_new(0)
	work: Arena[u64]=arena_new(0)
	derived: Arena[u64]=arena_new(0)
```

Even a plan with none of these tables populated pays for their
initial capacity. I wanted independently typed, initially empty
arenas with storage allocated at first push. The original phases
one-row check failed at 158,064 bytes with three extra arenas.
Packing these tables and the new write declarations into the
existing traversal arena brought that check to 154,848 bytes.
The remaining margin is 152 bytes. This workaround requires
explicit suffix moves and offset checks on every table edit.

### Selecting borrowed test names

In the mount reload probe this failed with LSR1013.

```
pub fn probe(hit: bool) -> u32:
	facets no_gc
	var name=b"e"
	if hit: name=b"old"
	return name.len
```

I wanted to select one of several byte literals for a single call.
The fixture now updates scalar bounds and uses a single immutable
`let name=bytes.tail(pos).take(length)`. For the bad cursor case
`c.as_mut_slice().take(1)` yielded Slice instead of MutSlice
(LSR0105 and a subsequent LSR1003). A separate one-word array
provides the intended exclusive view.

### Wasm fixture frame

Two fixed arrays of 65,537 and 65,606 bytes in the direct slot probe
gave “stack frame size (132544) exceeds limit (65536)”. A minimal
shape is a function with a local FixedArray[u8,65606] passed as a
mutable slice to an encoder and then read back. The documented
--wasm-ld-arg=-zstack-size=262144 works for the test binary.
Production still takes caller slices.
