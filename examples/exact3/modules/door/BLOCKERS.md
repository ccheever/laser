# Door compatibility

## Remaining file blockers

**lib.rs, lines 62–64 of 1,375 (3 lines, 0.22%).** The generated native
binding cannot run in Rust constant evaluation. The predicate is K at
runtime. A const caller needs a const-capable binding for this pure K
function. Checking [the minimal file](repro/const.lsrk) from repro with
`$LASER check const.lsrk` on 3214567e gives

```
const.lsrk: K line 2: expected fn or pub fn
```

An answer table generated at build time would bypass the required runtime
call. This accounts for three lines in addition to the generic
serialization attributes below.

**Caller-selected Rust serializers and deserializers.** The five rows
below retain public Serialize and Deserialize derives. The door itself
does not take a serialized document as input. The adapter sends typed
values, including JSON trees, through indexed K rows. A dependent can
still serialize the Rust types, for example Binding in DoorSnapshot.
K supports neither a generic Serializer parameter nor the associated
visitor and output types of arbitrary Rust implementations. A JSON
writer alone would change this API. A K request table can describe
a closed set of operations but cannot implement the caller's open trait
and its associated types. I want a generated trait binding for these
public data declarations. The concrete blocker is shown in
[serde.lsrk](repro/serde.lsrk). On 3214567e, `$LASER check serde.lsrk` gave

```
check serde.lsrk: FAILED (1.05 ms, 3 diags, 0/0 checks deleted)
  [LSR0101] Error line 1:1 (0..67): unknown type `Serializer`
  [LSR0101] Error line 1:1 (0..67): unknown type `Serializer`
  [LSR0107] Error line 3:2 (83..118): unknown method `serialize_u64` for this receiver
```

| File | Rust attribute lines | Share of source lines | Public types |
|---|---|---|---|
| handles.rs | 8, 11 | 2/161 (1.24%) | HandleId, SharedHandleRecord |
| lease.rs | 10, 13 | 2/449 (0.45%) | LeaseId, WaiterId |
| lib.rs | 40–41, 48–49, 68–69, 78, 101, 115, 128, 213 | 11/1,375 (0.80%) | Binding, CallOrigin, PermissionState, AvailabilityState, CallContext, CallbackAuthority, DoorError, DoorTraceEvent |
| streams.rs | 13, 19, 185 | 3/309 (0.97%) | HostClockMode, StreamRefusal, LossTolerantRecord |
| views.rs | 10, 19, 29 | 3/227 (1.32%) | ViewIncarnation, ViewCommandIntent, DiscardedViewCommand |

These counts locate source attributes, including serde rename rules.
They measure neither generated code size nor completion percentages.
The lib.rs total with the const limitation is 14/1,375 (1.02%).
The common blocker is an open Rust trait interface. Each file in the
table needs it even if the remaining projection requirements below
are resolved. The probes were rerun with compiler 3214567e.

### Other host requirements by file

The line counts below identify individual API boundaries in unmodified
Rust. They exclude the work already implemented inside their methods.
They should not be read as a count of the adapter or added to the
serialization counts as a measure of progress.

| File | Rust lines affected | Required capability |
|---|---|---|
| lib.rs | 4 reference signatures at 536, 990, 1141, 1153 | [Return a borrow from an owner](repro/borrowed.lsrk) for bindings, durable results, pending calls and trace. The public grant collections at 292–294 also remain directly writable Rust fields. |
| lease.rs | 2 public fields at 22–23 | A suspended token exposes an owned Rust set and epoch map. Those outputs are materialized at the boundary. The two serde attributes above are the remaining compiler blocker. |
| streams.rs | 3 payload fields at 32, 102, 206 and 2 callback sites at 146 and 273 | [Opaque Rust payloads](repro/generic.lsrk) and [runtime callbacks](repro/callback.lsrk) with Rust Clone, Drop, PartialEq and capturing FnMut. Terminal error at 179 also returns a borrow. |
| views.rs | 3 signatures at 194, 220, 224 | [Return a borrow](repro/borrowed.lsrk) for discarded commands, a JSON value and the frozen map. Equality still compares projected JSON values in Rust. |
| handles.rs | 2 signatures at 90, 158 | [Return a borrow](repro/borrowed.lsrk) for a typed record and release-order slice. |

Rust keeps only the requested borrow projections until invalidation. The
session and handle decisions do not read these copies. Public mutable
fields and owned return values have to preserve their Rust layouts.

## Friction

### Named operations and caller closures

The two terminal comparison policies are conventional named functions
in streams.lsrk. The original positional call failed with LSR0108 because
the first two scalar types coincide. Supplying left, right and status
labels worked. I would like to pass a caller-defined operation and its
environment through a native export as well. The smallest example is

```
@export_abi
pub fn deliver(seq: u32, accept: fn(u32) -> bool) -> bool:
	return accept(seq)
```

Running `$LASER check callback.lsrk` in repro gave

```
check callback.lsrk: FAILED (0.24 ms, 1 diags, 0/0 checks deleted)
  [LSR0105] Error line 2:1 (12..70): function parameters require a private function. Export a wrapper with a concrete target
```

The two drain_batch methods accept open FnMut implementations. K
selects the batch and applies the returned status. Rust invokes the
closure with the requested payload loans. A closed list of concrete
targets cannot cover the API.

### Foreign payloads and references

For streams.rs T: Clone in LatestValueStream, LosslessStream and LossTolerantStream,
I want a K owner with move, borrow, clone and drop for a host payload.
The following probe cannot even name the foreign element.

```
owner DoorStream:
	items: Arena[T]=arena_new(0)
	fn push(item: T) -> bool:
		facets no_gc
		return items.push(item)
check generic.lsrk: FAILED (0.32 ms, 7 diags, 0/0 checks deleted)
  [LSR0101] Error line 3:2 (49..74): unknown type `T`
  [LSR0102] Error line 3:2 (49..74): Arena requires a record, scalar or handle element type
  [LSR0101] Error line 3:2 (49..74): unknown type `T`
  [LSR0101] Error line 3:2 (49..74): unknown type `T`
  [LSR0102] Error line 3:2 (49..74): Arena requires a record, scalar or handle element type
  [LSR0101] Error line 3:2 (49..74): unknown type `T`
  [LSR0107] Error line 5:3 (92..115): unknown method `push` for this receiver
```

Use opaque tokens for T and host projections for borrowed Rust types.
K decides the enqueue, eviction, callback batch, consume and terminal actions.
The adapter must physically retain, clone and drop T. Analogous Rust references
include &SharedHandleRecord and &[DoorTraceEvent]. A K owner can only send
copied messages. Keep these limitations visible in coverage.

### Wasm arenas resolved in compiler update 4

The earlier build of [probe.lsrk](repro/probe.lsrk) reported
`error: unknown type name 'LaserArena'`. On 3214567e the same
`laser build probe.lsrk --target=wasm32 --lean -o probe.wasm` succeeds.
That owner alone exports no runnable test. The additional stateful
Wasm unit exercises the actual dispatch and arena algorithms in Node.

### Native storage limits

I wanted a dynamically growing native owner capable of the same
large loans as the Rust host. From repro, run

```sh
"$LASER" build probe.lsrk --release --lean --owner DoorStore --emit-abi "$OUT" --static-lib "$OUT/libprobe.a"
```

With 3214567e, probe.rs line 129 checks
`if arg_data.len() > i32::MAX as usize { return Err(Error::Bounds); }`.
The slow path in probe.c line 1114 refuses an append at INT32_MAX
elements. Even an unbudgeted arena has this limit. This cuts across
the entire owner. It has no single Rust source line. One packet uses
four length bytes plus one byte per payload byte. New tests force small
budgets to check packet rollback, failed relocation and history growth.
The session no longer keeps completed JSON trees in the active table.
Live data, permanent names and required histories remain subject to the
compiler limit. A failed general row append still invalidates the owner.
The public Rust API has no matching resource error on infallible methods.
I want a segmented native arena with a wider logical index and a way to
propagate allocation failures through a generated owner method.

### Indexed writes and failed allocation

A direct assignment `r[p].d=x[2]` gave
`native K build: K line 332: use a simple index and bind the new field value before assignment`.
I used `let payload=x[2]` then `r[p].d=payload`. I want the first form.
A fallible append written as `if not r.push(v): fail 1` gave
`row.lsrk: K line 6: use an explicit return, binding or assignment`.
I use a checked precondition to abort the owner on allocation failure.

### Validation stack cutpoint

For lib.rs validate_json_value I wanted the direct index below.
```
record Cell:
	n: u32
pub fn probe(n: u32) -> u32:
	facets no_gc, fuel
	var stack: Arena[Cell]=arena_new(0)
	if not stack.push(Cell(n: n)): return 0
	while stack.len!=0:
		let task=stack.at(stack.len-1)
		stack.pop()
		if task.n!=0: return 1
	return 0
verify cut.lsrk: RESIDUALS (532.23 ms)
  Tier-1 verified 1/1 fns, score=1.000
  cut.probe (function 0), declared on K line 3: Lean cutpoint check failed. Function not proved.
  Tier-1 fn probe: 2/2 checks deleted, 0 farkas certs, 0 residuals
  LEAN CERTIFY_FAILED (531.56 ms, 0/2 sites Lean-certified, fail-closed mask applied)
    [LEAN_CUTPOINT_FAIL] probe (line 3:1 (21..49)) [fn_cutpoint]: Lean Checker rejected function `probe` cutpoints or acyclicity check (entire function mask revoked fail-closed)
      hint: Check loop `invariant` clauses (must hold at entry, back-edge, and continue) and ensure call graph is acyclic.
    [LEAN_CUTPOINT_FAIL] probe (line 8:3 (171..201)) site #0 [bounds_check]: site #0 (bounds_check) revoked because a loop/branch cutpoint in `probe` failed
      hint: Strengthen the enclosing loop `invariant` so entry and back-edge Farkas certificates succeed.
    [LEAN_CUTPOINT_FAIL] probe (line 8:3 (171..201)) site #1 [arith_overflow]: site #1 (arith_overflow) revoked because a loop/branch cutpoint in `probe` failed
      hint: Strengthen the enclosing loop `invariant` so entry and back-edge Farkas certificates succeed.
```
Binding top=stack.len-1 and binding the row count before the field loop fixed both sites (WORKAROUNDS 11).

### Owner methods returning a borrow

The public APIs include HandleTable::validate_for_consumer returning
&SharedHandleRecord, PublishedSnapshots::read returning Option<&Json>,
LeaseManager's owned epoch map in a public SuspendedLeaseToken, and
ModuleDoor::pending_call, lookup_durable and trace. I want a read loan
whose Rust lifetime is tied to the owner, with no second allocation.
Even a slice result in an owner failed. The scalar control that replaces
Slice[u8] with u32 and the literal with x builds.

```
owner DoorSnapshots:
	x: u32=0
	fn read() -> Slice[u8]:
		facets no_gc
		return b"value"

laser build borrowed.lsrk --release --owner DoorSnapshots --lean --emit-abi probeabi
native K build: K line 3: a borrowed slice cannot escape an owner method
```

I use synchronous edit-slice outputs and Rust materializations for
references and public containers. Clone transports the four arenas of cloneable stores
between fresh owners by copying typed chunks. Private Debug text differs.
ModuleDoor's public mutable fields and SessionGrants' BTreeMaps can be
edited by Rust without a method call. The adapter loads the grants during
construction or checking. It cannot observe arbitrary direct writes to
public fields on an active object. The generated owner Session uses
NonNull<c_void> and an exclusive call interface. I did not assert thread
safety for this experimental binding.

### Generic Rust serializers

The derives on HandleId, SharedHandleRecord, LeaseId, WaiterId,
ViewIncarnation, ViewCommandIntent, DiscardedViewCommand and the lib.rs
types take a caller-selected serde::Serializer or Deserializer. I wanted
to own those representations from K through a generated trait binding.

```
pub fn door_serialize(id: u64, edit serializer: Serializer) -> u64:
	facets no_gc
	return serializer.serialize_u64(id)

laser check serde.lsrk
check serde.lsrk: FAILED (1.05 ms, 3 diags, 0/0 checks deleted)
  [LSR0101] Error line 1:1 (0..67): unknown type `Serializer`
  [LSR0101] Error line 1:1 (0..67): unknown type `Serializer`
  [LSR0107] Error line 3:2 (83..118): unknown method `serialize_u64` for this receiver
```

The adapter extracts the original data declarations and derives. The
protocol itself uses K rows and K-owned trees. A byte codec for a single
format cannot satisfy the generic trait contract.

### Constant evaluation

lib.rs CallOrigin::allows_interactive_auth is a Rust const fn. I wanted
a generated Rust binding usable at compile time.

```
@export_abi
pub const fn door_interactive(origin: u32) -> bool:
	facets no_gc
	return origin<=1

laser check const.lsrk
const.lsrk: K line 2: expected fn or pub fn
```

The runtime binding calls the K function in every case. A caller in a
const context cannot use this adapter.

### Dependency resolution and imports

The schema dependency now supplies the required K implementation.
Generation, validation, diagnostics, support evaluation, effective
resources and response predicates run in the separate K library.
The shared engine record contains nested ranges, so its loan uses an
offset into the binary pool. The shared type is unchanged. Update 6 supports nested
numeric records and mutable cross-file function arguments. Owner imports
are limited to declarations. DoorTrace is now a real import. The
function bodies still need an ordered join in the owner unit.

After a grants refresh the previous manifest failed with

```
native K build: LSR0102 unknown K function `base_compare`
LSR0102 unknown K function `base_validate`
```

Adding vendor/base/text before grants in the owner and portable units
resolved both calls. It would help to have import checking for composed
K units before invoking a native build.

### Indexed updates

When importing public session fields I wanted `r[1].a=x[0]`.
The compiler reported

```
native K build: K line 2572: use a simple index and bind the new field value before assignment
```

I now load a local row, assign its fields and write it back once.

### Validation stack alternative

Changing the validation stack loop to an explicit break also failed.
The local top index was the important change. This alternate probe used
the same Cell definition and verifier as the first stack probe.

```
record Cell:
	n: u32
pub fn probe(n: u32) -> u32:
	facets no_gc, fuel
	var stack: Arena[Cell]=arena_new(0)
	if not stack.push(Cell(n: n)): return 0
	while true:
		if stack.len==0: break
		let task=stack.at(stack.len-1)
		stack.pop()
		if task.n!=0: return 1
	return 0
verify cut2.lsrk: RESIDUALS (11.81 ms)
  Tier-1 verified 1/1 fns, score=1.000
  cut2.probe (function 0), declared on K line 3: Lean cutpoint check failed. Function not proved.
  Tier-1 fn probe: 2/2 checks deleted, 0 farkas certs, 0 residuals
  LEAN CERTIFY_FAILED (11.29 ms, 0/2 sites Lean-certified, fail-closed mask applied)
    [LEAN_CUTPOINT_FAIL] probe (line 3:1 (21..49)) [fn_cutpoint]: Lean Checker rejected function `probe` cutpoints or acyclicity check (entire function mask revoked fail-closed)
      hint: Check loop `invariant` clauses (must hold at entry, back-edge, and continue) and ensure call graph is acyclic.
    [LEAN_CUTPOINT_FAIL] probe (line 9:3 (188..218)) site #0 [bounds_check]: site #0 (bounds_check) revoked because a loop/branch cutpoint in `probe` failed
      hint: Strengthen the enclosing loop `invariant` so entry and back-edge Farkas certificates succeed.
    [LEAN_CUTPOINT_FAIL] probe (line 9:3 (188..218)) site #1 [arith_overflow]: site #1 (arith_overflow) revoked because a loop/branch cutpoint in `probe` failed
      hint: Strengthen the enclosing loop `invariant` so entry and back-edge Farkas certificates succeed.

```

### Native owner library and binding pair

For the negative integration control I changed one K line in door_start
from `if s.e!=0: return 10` to `if s.e==0: return 10`. I wanted to
relink the same caller with an ABI-compatible alternate library. Linking
the new library with the old generated bindings gave

```
rust-lld: error: undefined symbol: laser_host__ko9_DoorStore_780af2c07a8f24f1_method7
```

The owner symbol changed across builds. The test now copies the
corresponding generated Rust binding at both switches.

### Residual checks in the shared decimal formatter

On 3214567e, run `"$LASER" verify vendor/base/number.lsrk --lean --json`.
The unit passes certification. Eight sites in base_shortest at lines
436–438, 441, 442, 444, 445 and 450 retain run-time checks. The first
diagnostic is

```
LEAN_CHECKER_MISMATCH
producer emitted a certificate for site #215 (call_requires), but Checker.lean rejected it (callee preconditions proved)
```

The same eight sites appear in both larger verification units. I kept
the published 007 source unchanged. I want the producer and checker
to agree on these calls. The guard remains in generated code.
