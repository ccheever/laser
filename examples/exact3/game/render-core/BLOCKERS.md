# Render core limits

## Friction

### Freestanding Wasm row copies

The Linux audit of 9103dc16d5 failed with
`wasm-ld-18: error: undefined symbol: memmove` building together.lsrk.
Reproduce the exact input with `python3 oracle/imports.py "$work" check`
in a new scratch directory. oracle/loans.py generates the K source.
The underlying operation is a whole record assignment through a loan.
The desired source remains the same. The Wasm compiler needs to lower
the copy without libc. Use oracle/wasm-cc.sh for Clang 18 with bulk
memory enabled, as in workaround 59. Verified locally with Clang 22.
The normal check still runs this probe. The fleet build links only
the actual production graph.

* macOS ar rejected the library archive step with
  `ar: illegal option -- D` and `ar rcsD failed (exit status: 1)`.
  The scratch bin directory selects the existing llvm-ar. K is unchanged.
* The Rust development suite requires Bun 1.4.5 and the other test
  programs built together. See REPORT.md for the original failures.

### Imported return types in generated tests

The stream packet test initially omitted the explicit types of the
locals inferred from imported constructors. The following is the
relevant reduction using the unchanged GPU provider.

```text
from "handle.lsrk" import gd_handles_new
pub fn test_rc_creation() -> bool:
	let t=gd_handles_new(generation: 9,first: 0)
	return t.next==0
```

LSR0203 reported a missing GdHandles and an inconsistent imported
layout. Name GdHandles directly in the import even if the local has
no type annotation. The same applies to GdStream. The production
test in device/stream/vectors.lsrk does both.

### Current boundaries on 3214567e

The earlier plain record import and edit errors are resolved.
The following independent files still fail with
`laser build FILE.lsrk --target=wasm32 --lean --release -o out.wasm`.

```text
// option.lsrk
pub sum Key:
	Missing
	Found(at: u32)

pub fn id(k: Key) -> Key:
	return k
```

LSR0105 requires a private payload sum. Keep a match and its private
sum together or pass checked numeric tags across a public boundary.

```text
// flags.lsrk
pub record Flag:
	flag: bool

pub fn first(rows: Slice[Flag]) -> bool:
	if rows.len==0: return false
	return rows[0].flag
```

LSR1003 requires fixed-width numeric rows. Joining alone cannot
solve that. Use u8 and check the tag or pass one Flag at a time.

```text
// loan.lsrk
pub fn size(edit slots: Arena[u32]) -> u32:
	return slots.len
```

A Wasm root cannot export an arena. Keep this function in a sibling
or remove pub in the scratch join. The host lends rows to the entry.
The renderer still joins private helpers called from other files.
A reduction of that dependency is below.

```text
// storage.lsrk
fn offset(p: u32) -> u32:
	return p

// stage.lsrk
from "storage.lsrk" import offset
pub fn end(p: u32) -> u32:
	return offset(p)
```

LSR0203 reports no public symbol and LSR0102 reports an unknown
function. The production example is rc_key_offset in keys/keys.lsrk, used by
keys/prepared.lsrk. Keep the private helper and its users together
until the provider publishes a public entry.

### Shared arguments on dc92ac9

The Rust `schedule.rs` builder accepts a rectangle and `depth_fit.rs`
publishes tiles. A single shared layout is possible but a record-valued
call to another native module still fails. Minimal sibling files follow.

```text
// fields.lsrk
pub record RcTile:
	x: u32

// fit.lsrk
from "fields.lsrk" import RcTile
pub fn rc_x(tile: RcTile) -> u32:
	return tile.x

// use.lsrk
from "fields.lsrk" import RcTile
from "fit.lsrk" import rc_x
pub fn rc_first() -> u32:
	return rc_x(RcTile(x: 1))
```

`"$LASER" build use.lsrk --lean --release --emit-abi abi` returned

```text
use.lsrk: K line 2: [LSR0203] public symbol fit.rc_x cannot be imported into K because argument 1 is neither a scalar nor a slice
```

The native port uses scalar rc_validate_tile_rect across files and
constructs RcTile locally. The test and ABI builds join the shared schema
once. A checked by-value record parameter with one declaring module would
allow direct calls. This limit leaves a workaround in K.

### Index proof friction

Rust writes `self.cameras[n] = Some(matrix)` in depth_fit.rs.
The K version writes a presence word and sixteen raw words per camera.
The smallest example I used is stride.lsrk.

```text
pub fn rc_place(n: u32, edit cameras: Slice[u32]) -> u32:
	facets no_gc
	if n>=4: return 4
	let at=n*17
	if cameras.len<at+17: return 3
	cameras[at]=1
	return 0
```

`"$LASER" verify stride.lsrk --lean --json` at dc92ac9 approved two
of three sites and reported the following residual at line 5.

```text
cannot prove `at <= 4294967278` from cutpoint facts: at - 17*n <= 0, cameras.len >= 0, n >= 0, n <= 3, at >= 0
```

I wrote `if at>51 or matrix.len!=16 or cameras.len<at+17: return 3`.
I want to omit the repeated `at>51` proof guard when the non-wrapping
multiply and the original `n<4` bound suffice. The first joined build
approved 56/75 sites. Local upper bounds raised this to 75/75. With
the composed builder the current result is 81/81.


### Provider node bounds

On 378c10b8 the game-data gd_height helper expects its caller to
supply a valid six-word node or GD_NONE. The smallest version of
this in the render-core pose directory is below.

```text
pub fn rc_height(nodes: Slice[u64], p: u32) -> u64:
	if p==0xffffffff: return 0
	return nodes[p+4]
```

The Lean run approved zero of two sites. It could not prove
`-nodes.len + p <= -5` or `p <= 4294967291`. A checked loan of
a six-word node could carry its extent to the field access. The
unchanged provider in the production join retains runtime checks
at all 77 residual sites, including the non-linear pack and casts.
Do not remove them. The render-core side guards the returned node
before reading a payload id.

## Integration dependencies

All groups have been taken in dependency order. See each coverage
table for the behavior that still depends on Rust. The values build shares the
schedule projection depth constant.
The order fixture directly constructs Rust chunks and mutates
entries in tests/unit/span_bounds.rs. Observer callbacks accept
borrowed slices of the real owner values. K selects their locations,
while the adapter retains and moves the Rust payloads. The pose
adapter retains physical owner values and encoder callbacks. The K tree from
game-data owns all three map indexes. The records group owns Users.
The live provider subsets for pose math and indexes are joined. The maximum backing loan remains u32::MAX bytes.

## Compile-time Rust builders

Rust exposes most ScheduledPass builders as const fn. The runtime
adapter forwards to K. A native library cannot be invoked in Rust constant
evaluation. The pinned tests and dependent use the builders at runtime.
Generate the existing SCHEDULE constant from rc_schedule only. A caller
that builds its own const pass still needs a const-compatible binding.

## Adoption

The shared-host runs show a builder and a fit regression versus shipping
Rust. The frame integration still pays for representation changes and
calls across the ABI. Leave production Rust in place. The assignment
also rules out independent reviewers, so the Astra 6.3, Fable and Neon
seats remain open and no rung 4 is claimed.

### Native result, explicit targets and record tests

At dc92ac9 the schema probe imported all 98 records and round-tripped
484 fields with native compilation and three-arm tests. Keep the schema
unchanged. The restrictions below still affect scheduled passes and
storage. Each example uses the tiny fields.lsrk above.

A Rust constructor such as ScheduledPass::color returns a value. I want
to call an equivalent constructor in a sibling module.

```text
// value.lsrk
from "fields.lsrk" import RcTile
pub fn rc_value(x: u32) -> RcTile:
	return RcTile(x:)

// ret.lsrk
from "value.lsrk" import rc_value
pub fn rc_result() -> u32:
	let t=rc_value(1)
	return t.x
```

`"$LASER" build ret.lsrk --lean --release --emit-abi returned` printed

```text
ret.lsrk: K line 1: [LSR0203] public symbol value.rc_value cannot be imported into K because its result is not scalar
```

For the frame's tile metadata I want the native import to work on
both explicit targets. The following file passes `laser test app.lsrk`
in all three arms.

```text
// app.lsrk
from "fields.lsrk" import RcTile
pub fn test_import() -> bool:
	let t=RcTile(x: 1)
	return t.x==1
```

Both `laser build app.lsrk --lean --release --target=native64 --emit-abi native`
and `laser build app.lsrk --lean --release --target=wasm32 -o app.wasm`
printed `--target requires a standalone K or Beam source file`. The root
build resolves imports in the ordered standalone source for these targets.

For value fields such as FrameAt.phase I would like to share a float.

```text
// wrong.lsrk
pub record RcFloat:
	x: f32

// float.lsrk
from "wrong.lsrk" import RcFloat
pub fn rc_read(row: RcFloat) -> f32:
	return row.x
```

`laser build float.lsrk --lean --release --emit-abi bad` printed the
following message with the scratch directory elided.

```text
float.lsrk: K line 1: wrong.lsrk: K line 2: public record fields require a fixed-width integer
```

Use the existing u32 phase bits. Sums use the frozen tag and payload.
No shared record in this crate currently needs the float exception.

### Sparse page and directory loans

The compiler at 378c10b8 accepts the system ar. The previous ar
workaround has been removed. SILENT-FINDINGS.md flags dormant copies
in vendor. No production unit in the current join reaches those files.

A minimal pattern from rc_runs_take is a mutable loan indexed after
a loop with two conditions.

```text
pub fn rc_first(edit holes: Slice[u64], used: u32) -> u64:
	facets no_gc, fuel
	if used>holes.len or used>0x7fffffff: return 0
	for i in 0..<used:
		if i>=holes.len: return 0
		if holes[i]!=0: return holes[i]
	return 0
```

The larger loop without the repeated guard left two holes.len bounds
and the final write after removal left one more. Lean reported
`cannot prove -holes.len + i <= -1`. The explicit guard at the loan
site and another after the helper call take the allocator from 426/429
to 429/429 with the rest of storage. Desired form uses the prefix
bound once and retains the slice length across calls.

### Endpoint and counter checks

The K parser refuses a local named out with
`[LSR0002] expected binding name; found out`. The replay uses output.

```text
pub fn rc_increment(users: u32) -> u32:
	facets no_gc
	if users>=0xffffffff: return 0
	return users+1
```

In rc_pose_use and rc_pose_next, an equality guard against the unsigned
maximum left `cannot prove users <= 4294967294` and
`cannot prove generation <= 4294967294`. Using >= instead of ==
closes both sites. The desired form recognizes that excluding the
maximum of u32 proves room for the increment.

### Copy of proven subranges

In mirror.rs, filling the distant range before the first pose should
permit copying an already initialized prefix. K's slice copy accepts
the syntax below. The full optimization left seven residual sites.

```text
pub fn rc_repeat(edit data: Slice[u8], old, cursor, n: u32) -> bool:
	facets no_gc, fuel
	if cursor>data.len or old>cursor: return false
	if n>data.len-cursor or n>data.len-old: return false
	data.copy(cursor,old,n)
	return true
```

In the guarded doubling loop the exact failed obligation included
`cannot prove -data.len + __k1115_b + __k1115_r <= -1`. The desired
operation preserves the source and destination bounds in the lowering.
The implemented loop checks each index and copies one stride behind.
The hole shift likewise uses bounded loops.

## Friction on 378c10b8

### Native record loans and the order observer

All 98 layouts can enter an exported operation through a read-only
SlabView and an editable Slice. Importing that operation in another
native K file still fails. With fields.lsrk declaring the unchanged
RcOrderEntry from types.lsrk, the reproducer is below.

```text
// helper.lsrk
from "fields.lsrk" import RcOrderEntry
@export_abi
pub fn rc_touch(rows: SlabView[RcOrderEntry]) -> u32:
	facets no_gc
	if rows.len==0: return 0
	return rows[0].slot

// use.lsrk
from "fields.lsrk" import RcOrderEntry
from "helper.lsrk" import rc_touch

pub fn rc_read(rows: SlabView[RcOrderEntry]) -> u32:
	return rc_touch(rows:)
```

The command `laser build use.lsrk --lean --release --emit-abi bridge`
gave both messages below. A control with Slice[u32] and the two
unused type imports removed built and approved 1/1 site.

```text
use.lsrk: K line 5: [LSR0102] unknown K function `rc_touch`
use.lsrk: K line 2: [LSR0203] public symbol helper.rc_touch cannot be imported into K because argument 1 is neither a scalar nor a slice
```

Inside one module, replacing SlabView with a read-only Slice produced
`[LSR0102] a record element type needs edit rows: Slice[Row] or a read-only SlabView[Row]`.
Use SlabView at the exported boundary and join the helper and caller.
It would be useful to import a checked SlabView signature directly.

The Rust observer in order.rs takes &[Entry]. Each Entry includes a
live game-core Owner, whose instance variant retains reference-counted
key bytes. A frozen RcOrderEntry has a numeric handle. The records and
spatial writers still need to supply the live handle owners and consume
the changes. In the meantime Rust retains the full payloads for callbacks
and the unmodified fixture which mutates the chunk vectors directly.
A local K chunk following the declaration of RcOrderEntry also fails.

```text
pub fn rc_chunk() -> u32:
	facets no_gc
	var entries: FixedArray[RcOrderEntry,512]=fixed_new()
	return entries[0].slot
```

The Wasm build reports `[LSR0102] FixedArray requires a scalar element type and a length`.
K uses scalar loans for the published ids. A fixed array of records
would help when the complete owning handle directory is available.

### Scoped keys and encoder callbacks

The Rust Instances::taken operation returns retained owner values.
A private record storing their borrowed bytes fails as follows.

```text
record RcTaken:
	scope: u64
	key: Slice[u8]

pub fn rc_key_size(t: RcTaken) -> u32:
	facets no_gc
	return t.key.len
```

``[LSR1001] record `RcTaken` field `key` stores a second-class view type (violates Law 1/2)``.
Preserve that restriction. Store stable handles to the owner table
when the producer and records groups can transfer those values. The
current adapter retains the actual Rust key for the output vector.

The original Generations::write_entity_run lends bytes to a Rust
FnOnce. The smallest attempted K callback fails in the parser.

```text
pub fn rc_writing(edit row: Slice[u8], encode: fn(Slice[u8]) -> u32) -> u32:
	return encode(row)
```

```text
setter.lsrk: K line 1: [LSR0005] expected type; found `fn`
```

Use a K write plan followed by an exact loan and a K commit. The host
calls the encoder between them. No publication follows a failed writer.
A synchronous callback with a nonescaping edit loan would remove this
piece of adapter code.

### Derived page bounds

```text
pub fn rc_tail(data: Slice[u64], base: u32) -> u64:
	facets no_gc
	if base>=data.len or data.len-base<65: return 0
	let loan=data.tail(base).take(64)
	return loan[0]
```

This verified at 3/4 with `cannot prove __t0.len >= 64`. Binding
`let page=data.tail(base)` and checking `if page.len<64: return 0`
before taking 64 words verified at 4/4. For an editable page, write
the population through that same loan. A separate access to the
parent triggers LSR1003. See [the proposal](tail-length.rfc.md).

## Values boundaries

* Compile the disposable overlay with the literal construction
  `Camera { pose, lens }` in the camera adapter. Rust gives E0639,
  `cannot create non-exhaustive struct using struct expression`.
  Copying the input and assigning both fields fixes that compile failure.
  The public camera and the listed Place witness remain host types.
  An independent `impl Component for Place` must supply `const LISTED:
  Listed`. The witness is defined by the Rust components macro. Compare
  `game/store/src/component.rs` and the single-list invocation in looks.rs.
* The refusal sidecar still discovers format strings from the declarations
  in src/refusal.rs. The minimal consumer in tests/refusal_wire.rs also
  calls Refusal::write with a closure that returns its own error type.
  K writes the chunks and boundaries. The host executes that fallible
  closure, traverses the public Rust enum and renders development panics.
  To reproduce the boundary, run the refusal_wire case with a one-byte
  short sink as in the unmodified test. The wire writer must propagate
  its exact error and stop. This does not establish a K panic runtime.
* The first overlay still applied the mirrored development view in Rust.
  rc_mirrored now owns that operation. The native replay of view.rs needs cfg(test) fault
  dispatch and a non-exhaustive host camera. The original zero-shift
  cases call new::<2> and new::<3> and distinguish the signs of zero.
  Preserve the explicit f32 zero in rc_view_build.

## Shader table and snippets

* The public ShaderKeys field is a Rust BTreeMap. The fixture
  tests/key_refusals.rs removes a selection through keys.0 directly,
  with no method on the containing type. To reproduce, construct
  ShaderKeys::default(), call keys.0.insert(selection, row) and then
  keys.0.clear(). Neither mutation reaches a K call. K decodes and
  validates the wire table and checks stale keys. Rust retains the
  map, provenance, resident renderer slots and callback errors. A new
  resident table needs an opaque owner at that public boundary.
* Call ShaderSnippet::new on a Data record with two fields and pass
  the fields reversed. T::shape() supplies the reflected Rust names and
  order. Those type witnesses are still provided by the registry.
  The 32-bit field mask cannot represent a 33rd independent flag.
  rc_snippet_pack refuses that request before writes.
* Lean failed with `unit.function 39 failed Lean cutpoint check`
  for the loop `for i in 0..<slots*4:` in rc_snippet_pack. Binding
  the product to lanes first passed. The sibling blend function and
  the Wasm bundle replay showed the same symptom. The desired form
  is the direct bounded product after the widened capacity check.

## Spatial observer and store

The native and Wasm builds accept RcBox3. The remaining boundary is
the live order observer. Reproduce by reading the entry.key owner in
src/order.rs and running the unchanged tests/unit/cull_edits.rs
mixed_chunks_emit_forward_with_linear_span_copies and
narrow_batches_seek_the_first_overlapping_band. Both construct the
Rust ChunkBox and Band layouts directly. The latter switches seek
strategy to catch a scan of every prefix. Serializing an entire chunk
for each query loses that bound. The current adapter calls K for each
visited band, its box and its run transition. The Rust observer still
owns the binary seek, entries, callbacks and publishing the spans.
Store::sync_spatial also passes mutable chunks, order and the observer
into List::rekey. The same &[Entry] ownership reproducer above applies.
Until the order observer can lend a stable K directory across these
callbacks, spatial.rs and spatial/store.rs stay partial.

The spatial replay also tried to pass dst.as_mut_slice().take(20) to
an edit Slice[u32] argument. The compiler reports LSR0105, expected
MutSlice[u32], found Slice[u32]. Separate arrays of length 20 and 21
test both sides. I would like a checked mutable prefix with the same
exclusive loan.

## Geometry users and producer layers

Reproduce the remaining geometry boundary with tests/unit/reaches.rs
and src/records/geometry.rs WorldUsers::Many. The existing renderer
stores a KeySet of ViewKey and exposes iterators borrowing the live
set. Its keys and cached reach values still need a K owner shared
with the records and frame groups. The native ABI cannot return a
Rust iterator over the live keys. The current K reach is computed
on a cache miss, with the map retained in Rust.

For layers run the mips::narrow_partial_chains_upload_each_row_once_and_leave_the_layer_queue_empty
case. Producer::layer(&mut self, binding, layer) returns a mutable
slice whose lifetime is tied to a dynamically dispatched producer.
The upload calls it again after every possible intervening write.
A cached loan or an enqueue-time snapshot would return stale pixels.
The adapter lends the current bytes per operation. The host still owns
the queue, registration lookup and command handles. rc_layers_write
and the existing mirror ABI reject loans longer than u32::MAX. The
binding reproducer is u32::try_from(src.len()) on a larger slice,
which returns LaserError::OverflowTrap. Splitting that loan while
keeping a single dirty publication remains open.

## Records and clips

Run tests/unit/counted_membership.rs and the two laws in counted.rs
with the debug adapter. The seeded scan must exceed the comparison
bound. rc_count_index uses six u64 words per position. A single
allocation for 715827883 distinct positions would need 4294967298
words, past the current u32 slice length. The Rust vector is not
restricted to that many positions on a 64-bit host. No dense count
owner is claimed for that range.

A live row in Store::set_ordered carries an Owner, Option<PoseRange>
and payload with lifetimes beyond a call. Reproduce by running the
lifetimes and scopes3 tests. The K adapter owns the transition decisions
and encoded bytes. It cannot export a borrowed Rust Owner or a KeyMap
iterator. The maps that back clip wakeups, record lookups, user sets
and callbacks still belong to the host. The counted draw also depends
on the ordinary batch path and the renderer's pipeline filter. The
actor that releases those loans must own the whole linked store.

### Clip conversion friction

The minimal expression f64_to_u32_sat(f32_to_f64(x)) in a u32 function
returns LSR0102 on compiler 2f0700f0. rc_edge uses two signed conversions
and a split at 2147483648.0. A saturating unsigned conversion would
remove that split. Upper-bound vectors include 3000000000.0 and the
pass edge rounded to 4294967296.0.

## Producer callback ownership

Reproduce with producer/check.sh and inspect the staged
producer/sync.rs, producer/registrar.rs and renderer.rs. A producer
registers a boxed trait object, borrows look and world data, and
calls back through Records while the renderer is mutably borrowed.
The current K API has no ownership of that callback or the backing
maps. Feeding a second renderer its lease does fail in K. The
remaining step is to suspend and resume each registration or sync
request with a typed loan for the selected resource. The displayed-time
writer now lives in K. Producer-specific shader and resource implementations remain external.
The user-facing static Adding borrow remains a Rust restriction.
See the clip conversion reproducer above for the phase cast.

## Device handles and host commands

Run device/check.sh and inspect the staged gpu/emit.rs and
gpu/named.rs. A binding transition needs the actual typed handle
from the host. A named retirement also walks the input groups
referencing that exact generation. K owns the transition and the
release decisions. The Rust adapter still owns those tables and
Command values. To reproduce the remaining dependency, omit the
host group lookup before SetBindGroup and rerun the suite's
two_producers_draw_in_one_pass case. The device requires a live
group handle from this generation. The remaining port needs a
shared K handle table and command sink for this protocol. The
other retained state is listed in device/coverage.csv.

## Waiting shelf tokens

Run arrival/check.sh and inspect arrival::tests in the staged
renderer. Two distinct Rc values holding the same value must not
cancel one another. A readiness closure may enqueue a replacement
during a drain. The K index only borrows the owner list and cannot
own or release Rc<dyn Any> or Box<dyn Fn()> stored by Shelves.
Reproduce the identity requirement with cancellation_keeps_the_other_shelf
and the scan limit with registration_and_cancellation_visit_only_the_named_scope.
A complete port needs a host-owned closure registry with stable
tokens and a K-owned scope index that retires those tokens.

## Sync and unwinding

Run sync/check.sh and inspect lifetime_and_unwind in adapter.log.
The original stack owns Sim, the borrowed view iterator and the
pending callback. On a failing callback it invokes Seated::drop.
K decides rollback, but cannot presently drive that Rust unwinding
or reborrow the simulation inside an exported callback. The overlay
therefore retains the guard and the extra subscription vectors.
See sync/oracle/original.py for a minimal drop harness with a
one-seat sink. To reproduce LSR1003, pass edit row: row.as_mut_slice()
and then producer: row[0] to rc_subscription. Bind the ID before
the loan. A snapshot argument before an edit in the same call
would avoid the temporary.

## Pass ownership

Run passes/check.sh and inspect the generated phases.rs and pixel.rs
in the root check's overlay. The K depth key consumes raw endpoints.
Building the order also requires the host's borrowed draw iterator,
producer-specific closures and live geometry index. A saved iterator
would outlive its borrow. Reproduce with the signed_zero_order fixture in
tests/unit/blended_depth.rs. It passes a live producer registration
and a batch list through the Rust order builder for each run.
Keep the Rust ordering container and callbacks until a shared owner
can publish that complete input snapshot. For pixel and post, the
named GPU tables in the device blocker and the owning seat are also
needed. Read the per-file boundaries in passes/coverage.csv.

## Frame and report ownership

Run the combined check and inspect frame/plan.rs in its overlay.
A post depth override changes the source of a pass after the
culling callback. Passing the declared target in place of the
resolver yields a different history. The minimal witnesses are
the named and unnamed rows with the same clear and load in
frame/oracle/vectors.txt. The latter discards the last store.
K scans the history, but the typed target registry, the command
list and the borrowed producer invocations still live in Rust.
The report also calls a producer with a borrowed Posed record.
See tests/hostless.rs and the compile-fail examples in src/lib.rs.
A complete owner needs the device handles, callbacks and Sim data
under the same publication protocol. The Rust module system and Bun
source registration are host facilities.

### Frame verifier friction

With axis = i % 2 in a four-step loop the verifier rejected
grid[2+axis] on a six-word input. See frame/report.lsrk. Removing
the axis guard reproduces the bounds and arithmetic obligations.
It also rejected as_u64(first)+as_u64(at) for u32 operands. The
sum fits 33 bits. Carry those interval facts automatically.
RcStamp(world:,overlay:,target:,settled:) produced LSR0109 and
LSR0105. Named fields still require declaration order. Sorting
them resolved both errors. Permit named fields in either order.


## Registration helper outside the renderer

Run `every_test_file_is_registered` in the suite and inspect
`tests/suite/registered.rs`. It calls Bun with the test executable
and the companion script. The script checks Cargo artifacts, paths,
source declarations and negative fixtures. A trace of the test
contains no call to K. Keep that helper in the host and give it no
renderer replay credit. The two renderer examples in tests/suite.rs
have their own calls to the K schedule and draw builders.

## Update 6 registration and remaining callback limits

The sibling edit limitation above changed in 335a4d45. The new
[registration test](shared/test.lsrk) checks an editable shared
record and a borrowed arena on native64 and wasm32.

### Arena visibility

In shared/registered.lsrk the smallest affected signature is
`pub fn rc_registration_find(edit rows: Arena[RcRegistrationState], renderer: u64, owner: u32) -> bool`.
An imported sibling can use this function. Copy it into a file
called joined.lsrk and run `laser build joined.lsrk --release --lean --target=wasm32 -o joined.wasm`.
Leaving this helper public at the root produced the following error.

```text
error: joined.rc_registration_find: Wasm Arena, Pool and Handle values must stay inside a call. Export a function that operates on caller slices.
```

The host entry build keeps arena borrowers internal, as they are in
the sibling graph. A source-level module visibility modifier would
let a single module preserve the same boundary directly. Attempting
`rows.as_slice()` for an arena of record rows first gave
``[LSR0107] unknown Arena method `as_slice` ``. Borrow the arena itself
and use rows.at(owner) after the length guard. A nonzero arena_new
argument creates initialized elements. Starting the two-append test
with arena_new(2) returned false in all three native arms and Wasm.
The test now starts with arena_new(0) and checks the first append at
slot zero.

### Open producer implementations

The header's five selectors and the displayed-time writer no longer
need callbacks. The rest of Registered includes resource owners and
producer-specific hooks. To see why the named operation rule alone
cannot replace every producer, compare tests/producer_time.rs Idle
with tests/displayed_tick.rs Probe. Idle::until mutates an Rc<Cell>
even through a shared reference. Probe does not implement until.
A producer may instead return its own mutable layer or modify Records
while borrowing a view of Sim. A stored request can select such an
operation. Its external implementation still has to hold the mutable
payload and furnish that loan. Keep the trait calls in the host until
those owners have a K contract. See NEEDS.md for dependencies.

### Slot lookup across sibling modules

A local FixedArray[RcSlotRoute,4] declared in a sibling of its
definition failed with LSR1003, “a local record array needs a locally
declared row”. Attempting as_mut_slice on that array gave LSR0107.
The Wasm host and native probe now lend actual rows, with independent
Map and BTreeMap oracles. In shared/slots.lsrk, passing the editable
rows from rc_slot_bind directly to the read-only rc_slot_index
failed with LSR0105, expected SlabView but found Slice. Registration
checks backwards before moving the suffix. An explicit read-only
reborrow scoped to one call would allow reuse of the search.

The Slot still contains a Box of an external producer, a device
shader key, storage with live users and a moved list sorted by
(Scope, Owner). The private GcOwner declaration does not export a
retained instance key or ordering and release operations. Copying
its span to an independently owned table would outlive that loan.
The live contract is listed in NEEDS.md.

## Remaining owners after the shared changes

The provider gap reported at 03cc742837 has closed. At 31a620780c
all ten contracts have checked snapshots. See NEEDS.md for consumer
weights and shared/providers.json for the independent tests. Producer
and sync still need a shared pool of actual owners, a live simulation
loan and a type registry supplied by the caller. The provider cannot
keep a Rust-owned payload alive unless the caller transfers its claim.
The renderer also needs to commit and cancel the command stream across
the whole frame before the Rust command queue can be removed.

The frame::Writer contract crosses gpu/device on every
command. In frame.rs Writer::write submits Command::WriteBuffer
with a typed handle and a ByteRange into the final frame. The byte
copy is in K. A Slice[u8] or an arena scoped to a Wasm call cannot
keep the command and its borrowed ranges live across producer
callbacks and frame handoff. A u32 command tag alone would still
require Rust to make all the typed commands and retain the device
owners. In renderer::Seat, reading the overlay can unwind while the
seat is removed. The guard restores the live seat, its presentation
lifetime, restart cursor and Owner set. The serial and rollback
choices in K do not supply those loans. The same external constraints
block fully replacing the device, the slot and the producer store.
The per-file boundaries in the group ledgers remain authoritative.

The local array part of LSR1003 above is resolved with 3214567e.
The additional test_rc_slot_routes lends four imported fixed rows to
rc_slot_bind and rc_slot_find. Both host-side guard tests still run.
Such an array lasts only for one call and is limited to 4,096 bytes.
The live producer directory can exceed that and survives every frame.
Its caller lends storage for the occupied prefix and the spare row.

### Reading a borrowed row

The lookup in renderer.rs needs the same ordered search as insertion
into the producer_of index. Here is a reduction of the attempted
rc_slot_index call from rc_slot_bind on 3214567e.

```text
pub record Route:
	look: u64

fn first(rows: Slice[Route]) -> u64:
	requires rows.len>0
	return rows[0].look

pub fn update(edit rows: Slice[Route], look: u64) -> u64:
	requires rows.len>0
	let old=first(rows:)
	rows[0]=Route(look:)
	return old
```

Building reloan.lsrk with --lean --release --emit-abi abi returned

```text
[LSR0105] argument `rows` of `first`: expected `SlabView[Route]`, found `Slice[Route]`
```

The working binder scans backwards in K before shifting the suffix.
A [call-scoped read](readonly.rfc.md) would let it share the ordered
search with the lookup operation and then resume writing.

### Updating the reference count of a sampled attachment

On 3214567e, assigning `rows[0].views=0xffffffff` on a local
`FixedArray[RcSampleTarget,2]` returned `use a simple index and
bind the new field value before assignment`. Tests now assign the
whole row. Production code binds a local row, adjusts views and
writes the row back. A direct field update at a constant in-bounds
index would make the affected field explicit. The test also needed
an explicit RcAttachmentSize import despite inferring the variable
from rc_size_new. An omitted return type was refused on the pixel
reset, and `out` was reserved. The reset now reports whether it
released cached state. The shared checks passed after these edits.

### Grouped bit operations

In a new guard `action>>32!=1` returned LSR0010. Writing
`(action>>32)!=1` made the grouping explicit. No compiler change
is needed. One scratch append, including padding, must fit a single
u32 byte loan. The final frame itself uses u32 byte ranges.

### View and multisample integration on 3214567e

The native and wasm32 join at 10244761ed66 has 1,900 of 2,476 sites
approved. Against the emitter join all previously residual counts were
unchanged. The 54 new checks remain live. Six are in resource_map.lsrk
(rc_device_slot four, rc_device_row two). Two more are in the
accounting guard in rc_sample_account. The main remaining costs include
16 sites in rc_view_sweep and eight in rc_sample_drop. See
device/resource_map.lsrk and device/oracle/resource_test.lsrk for the
exact test. A valid AVL tree bounds the returned node position, but
the caller sees only the scalar offset after lookup. A checked slot
loan would carry that bound into the payload access.

The initial standalone map build showed 1,907 approvals from 2,475
sites before changing the map checks and adding sample-mode tests.
The graph changed between builds. The lower count is recorded here
as a source comparison. Rebuild with ./check.sh build to see the
remaining guards in the current graph.

In the release replay, comparing a masked value with zero without
parentheses produced LSR0010. Grouping the arithmetic alone failed
again. Parenthesizing each bitwise result fixed the replay. The Rust
witness used a local mode value that shadowed the generated mutable
parameter of the same name. A scalar-to-pointer cast then compiled
and crashed with SIGSEGV. The harness now reserves its internal names
and rejects a collision before compiling. This was a harness defect.

### Spatial observer prefix on 3214567e

A record array's read loan rejected `rows.as_slice().take(0)` with
LSR0107. An empty fixed array returned LSR0102 because the length
must be positive. The observer takes (entries, used) and checks
used against the backing length, including the empty case. A
read-only prefix operation for record rows, with the same lifetime
as the backing slice, would avoid carrying an extra live count.

### Chunk flags in a mutable slice

A single record can hold a bool. LSR1003 rejected the same
representation when a culling edit borrowed a slice of records.

```lsrk
pub record RcChunkBox:
	row: u32
	present: bool
	dirty: bool

pub fn flag(edit rows: Slice[RcChunkBox]) -> bool:
	return rows.len!=0 and rows[0].dirty
```

The failing handoff used `edit rows: Slice[RcChunkBox]`.
I wanted a boolean field with the same load and store checks as
a single record. I used two u32 flags instead.

The standalone release Wasm build reproduced LSR1003 for
`RcChunkBox.present` on 3214567e. This matches the restriction
in compiler Update 7.

### Fixed records in a borrowed subrange

The lazy pipeline replay needs to give a producer one mutable row,
then give a second producer a different row from the same table.
Passing a fixed record array through a mutable subrange failed with
LSR0107. A helper returning the subrange also failed. The working
replay uses separate fixed rows for the two producers, matching how
the renderer actually lends its jagged table.

The expression I wanted was
`rows.as_mut_slice().tail_mut(start).take_mut(length)`.
Keep a record slice loan through both bounds checks and end the loan
when the callee returns. Reject a second overlapping mutable loan.
The host must still validate the range and count the live entries.
The first test used the reserved name `out` and hit LSR0002.
The upload replay then hit LSR0109 because constructor fields must
follow declaration order. Moving pitch before offset fixed the replay.
No syntax or compiler source changed.

The second failure reduces to this shape

```lsrk
pub record LoanRow:
	value: u32

pub fn rc_loan_head(edit rows: Slice[LoanRow], start: u32) -> u32:
	requires start<rows.len
	let local=rows.tail_mut(start)
	let one=local.take_mut(1)
	return one[0].value
```

The same subrange operations work for primitive words in the
view-buffer replay. The failure involved a slice of records.

The standalone release Wasm build reproduced LSR0107 on
`tail_mut` and `take_mut`, followed by the unresolved `at`
operation on the result. Update 7 documents this restriction.
