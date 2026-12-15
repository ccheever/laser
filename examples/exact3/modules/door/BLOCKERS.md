## Friction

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
check generic.lsrk: FAILED (0.22 ms, 6 diags, 0/0 checks deleted)
  [LSR0101] Error line 3:2 (49..74): unknown type `T`
  [LSR0102] Error line 3:2 (49..74): Arena requires a record, scalar or handle element type
  [LSR0101] Error line 3:2 (49..74): unknown type `T`
  [LSR0101] Error line 3:2 (49..74): unknown type `T`
  [LSR0102] Error line 3:2 (49..74): Arena requires a record, scalar or handle element type
  [LSR0101] Error line 3:2 (49..74): unknown type `T`
```

Use opaque tokens for T and host projections for borrowed Rust types.
K decides the enqueue, eviction, callback batch, consume and terminal actions.
The adapter must physically retain, clone and drop T. Analogous Rust references
include &SharedHandleRecord and &[DoorTraceEvent]. A K owner can only send
copied messages. Keep these limitations visible in coverage.

### Freestanding Wasm lacks the Arena runtime

The lease.rs queue and handles.rs table need persistent, dynamically growing
storage. I want owner methods to build for Wasm. Running
`laser build probe.lsrk --target=wasm32 --lean -o probe.wasm` gives

```
record DoorRow:
	tag: u32
	x: u64

fn door_go(edit rows: Arena[DoorRow], op: u32, data: Slice[u64]) -> u64:
	facets no_gc, fuel
	if not rows.push(DoorRow(tag: op, x: data[0])): return 0
	return as_u64(rows.len)

owner DoorStore:
	rows: Arena[DoorRow]=arena_new(0)
	fn step(op: u32, data: Slice[u64]) -> u64:
		facets no_gc, fuel
		return door_go(edit rows:,op:,data:)
wasm32 clang failed (exit status: 1):
<stdin>:1305:24: error: unknown type name 'LaserArena'
 1305 | uint32_t laser_door_go(LaserArena * l_0, uint32_t l_1, LaserSliceU64 l_2, uint64_t *out_ret);
      |                        ^
<stdin>:1306:42: error: unknown type name 'LaserArena'
 1306 | uint32_t laser___ko9_DoorStore_call_step(LaserArena * l_0, uint32_t l_1, LaserSliceU64 l_2, uint64_t *out_ret);
      |                                          ^
<stdin>:1308:24: error: unknown type name 'LaserArena'
 1308 | uint32_t laser_door_go(LaserArena * l_0, uint32_t l_1, LaserSliceU64 l_2, uint64_t *out_ret) {
      |                        ^
<stdin>:1317:19: error: call to undeclared function 'laser_arena_push_sized'; ISO C99 and later do not support implicit function declarations [-Wimplicit-function-declaration]
 1317 |     bool _apo_1 = laser_arena_push_sized(l_0, &_ap_1, (uint32_t)sizeof(DoorRow));
      |                   ^
<stdin>:1327:42: error: unknown type name 'LaserArena'
 1327 | uint32_t laser___ko9_DoorStore_call_step(LaserArena * l_0, uint32_t l_1, LaserSliceU64 l_2, uint64_t *out_ret) {
      |                                          ^
5 errors generated.

```
Use native owners, test the portable scalar boundaries separately on Wasm.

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
native K build: K line 3: expected an initialized owner field
```

I use synchronous edit-slice outputs and Rust materializations for
references and public containers. Clone transports the three arenas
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
check serde.lsrk: FAILED (0.27 ms, 2 diags, 0/0 checks deleted)
  [LSR0101] Error line 1:1 (0..67): unknown type `Serializer`
  [LSR0101] Error line 1:1 (0..67): unknown type `Serializer`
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

### Missing dependency surface

At the last merge the schema lane listed ModuleSchema construction and
validation as Rust, and support.rs as untouched. K implements door's
support lookup and option checks in schema.lsrk. The K schema lane
supplies slice refusal and response predicate evaluation. ModuleDoor::new
still uses the dependency's Rust ModuleSchema::validate before projecting
rows. Full generation of digests and schema diagnostics is outside this
stand-in. The engine's shared EaDurableCompletion is a nested record
using ranges. Door uses a private row with a payload index in its blob
arena. The frozen engine declaration is unchanged. Record imports on
this compiler require public scalar fields. Cross-file mutating functions
still need Arena[DoorRow], so the build joins owner sources.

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
