# game-2d

## Friction

- Wasm emits a standalone file. Passing --emit-abi returned
  "wasm32 builds produce a Wasm module, not native artifacts".
  Use plain --target=wasm32 and the laser_ prefix on exports.
- The shared records describe renderer values. They carry no live
  authority over the Rust store. The current work uses scalar
  and slice exports with an explicit output lifetime.

### Pending picture test and Lean

The particle_pending.rs replay originally used this loop in the 10-round
fixture (the cursor holds visits, retained rows and writes).

```
while g2_pending_request(total: held, cursor: cursor.as_slice())==1:
    let base=cursor[0]*48
    let action=g2_pending_step(total: held, edit cursor: cursor.as_mut_slice(), result: answer.as_slice().take(size), edit payload: data.as_mut_slice().tail_mut(base).take_mut(48))
    if action==3: return false
    if action==2: writes=writes+1
```

All 66 three-arm tests passed but the Wasm test build reported
`error: wasm32 Lean certify gate failed (1131/1451 sites Lean-certified)`.
Verify localized it to `tests.g2_check_pending (function 72), declared on K line 830: Lean cutpoint check failed. Function not proved.`
Used a local end bound and checked each request plus the final stop.
I wanted the request-driven loop with a diagnostic on the exact edge
when verification fails. The change keeps all ten rounds and the stale
reinsert seed.

### Layer byte count
In layers.rs Layers::new this checked product fails on wasm32.
~~~
const G2_MAX_LAYERS: u32=256
@export_abi
pub fn g2_layer_bytes(count, w, h: u32) -> u64:
	if count==0 or count>G2_MAX_LAYERS or w==0 or h==0: return 0
	let pixels=as_u64(w)*%as_u64(h)
	let stride=as_u64(count)<<2
	if pixels>0xffffffffffffffff/stride: return 0
	return pixels*%stride
$LASER build size.lsrk --lean --release --target=wasm32
wasm32 clang failed (exit status: 1):
wasm-ld: error: $TMPDIR/--574c6e.o: undefined symbol: __multi3
clang: error: linker command failed with exit code 1 (use -v to see invocation)

~~~
I wanted a checked u64 product with no host calls. LLVM recognized
a widened product even after the wrapping divide-back check. Moving
the factor of four out of the stride and using a 62-bit bound permits
the same check with the current Wasm linker. The particle clock also
hit "[LSR0102] unknown K function f64_to_u32_sat". Used signed
saturation within the validated 0 through 255 range.

### Borrowed records and retained collections

~~~
pub record G2Held:
	bytes: Slice[u8]

@export_abi
pub fn g2_held(held: G2Held) -> u32:
	return held.bytes.len
$LASER build borrow.lsrk --lean --release --emit-abi abi --static-lib held.a
borrow.lsrk: K line 2: public record fields require a fixed-width integer
~~~

Rust sites include GlyphSet.rgba and PreparedSet.glyphs in text.rs,
SyncState.atlas and .layers in lib.rs and Posed.payload in report.rs.
I wanted a borrowed public view with a checked lifetime for an owned
collection and an explicit output window. Use separate slices for
each call. Rust still holds backing storage and renderer capabilities.
A borrow restriction alone does not preclude an indexed arena design.

### Direct literal method calls

The producer-name fixture for report.rs used this expression.
~~~
pub fn test_literals() -> bool:
	let producer=b"spritesanother".tail(0).take(7)
	return producer.len==7
$LASER test literal.lsrk
[LSR0107] unsupported call target in K
[LSR0107] unsupported call target in K
~~~
Bind names to the byte literal, then call names.tail(start).take(7). I wanted the same method on the literal.

### Additional attempts

* The original unoptimized test module stopped in
  `laser_g2_check_shader` with `RuntimeError: memory access out of bounds`.
  Relinking those same tests with a 1 MiB stack passed 143/143. The current
  test driver uses `--wasm-ld-arg -zstack-size=1048576`. The library uses
  the default. A frame-size diagnostic was the missing feedback on the
  earlier compiler. Update 3 now checks oversized frames.
* `for i in 0..<6` in the shape field edit fixture passed three-arm tests
  but gave `error: wasm32 Lean certify gate failed (3423/4339 sites Lean-certified)`
  and 288/357 in isolation. Verification pointed to a Lean cutpoint.
  Checking all six fixed offsets explicitly worked. Prefer the original
  loop with residual checks on unproved offsets. Update 3 permits these.
* [LSR0109] named argument `dst:` does not match parameter `rows` of
  `g2_columns` (possible swapped arguments!) was a caller error. Use
  `edit rows:`. The projection buffer named `out` collided with syntax.
  I used `box_words`. A location on the name itself would help.
* Keep full scalar and slice definitions in the driver. Plain imports
  now work for the renderer records in repro/. The portability question
  is how to retain a live resource safely once its lending call ends.
  Exporting an Arena still provides no usable Rust binding. I used
  per-call windows, ordered K indices and full host tokens instead.

## What keeps each remaining implementation mixed

Update 6 allows shared records and mutable loans between K functions
during a call. The custom glyph paths now keep K's prepared eight-word
rows and three-word kerning pairs in boxed windows. K reads those words
directly on later layouts. Rust retains the allocations, handles and
public const constructors. An internal arena loan ends before the next
producer callback. A host-managed owner with fixed capacity would still
have to obtain and release valid renderer tokens. A private function
parameter can name a K operation known at compile time. It cannot
capture a live Shelf or act as a stored foreign renderer closure.

The renderer schema describes values. It cannot confer live authority.
At merge 42c52d628e the provider lists partial clip and records files
in records/coverage.csv, partial producer registration and sync in
producer/coverage.csv, batch in passes/coverage.csv, report in
frame/coverage.csv and waits in arrival/coverage.csv. In particular,
the K clip store tracks 64 slots and validates generations. It cannot
independently mint ids that the actual Records instance will accept.
The K port uses the real host methods as completions.

The figures measure the remaining Rust surface of each affected region.
Run `python3 repro/held.py WORK` on the workspace printed by the full
check. It counts unchanged physical lines there, ignoring blank and
comment-only lines, with the original file length as denominator.
The counts include signatures and delimiters and exclude rewritten
adapter glue. They measure the affected source surface, including
public Rust wrappers. They are upper estimates of remaining work.
For the picture example the measured region now spans lines 11–86,
including the game and view declarations, using the same matching
rule as the library. Previous reports counted the smaller startup
region without comparing it against the adapter.

| Rust file and measured lines | Share | Capability needed and remaining work | Minimal K |
|---|---:|---|---|
| hud.rs 81–320,459–842 | 449/842 (53.3%) | Live producer clip table. K edits the complete held rows, instance keys and pending views. Records::alloc_clip, update_clip and free_clip must use the original ClipId. Rust retains HUD look wrappers, shader registration and record publication. | identity.lsrk |
| late.rs 10–157 | 89/157 (56.7%) | Renderer-owned wait subscription. K orders both token tables and emits the edit and subscription together before publication. The shelf closure and Rc wait identity have to remain the same object until cancellation. | subscription.lsrk |
| layers.rs 53–572,608–673 | 242/729 (33.2%) | Live texture registrar. Rust registers arrays and bindings with Registrar::array. K emits declarations, samples and vertex patches including glyph pictures and the placeholder. | loans.lsrk |
| lib.rs 204–747 | 466/747 (62.4%) | Producer registration with a live pass. K chooses pose callbacks, sampler, quad bytes, kind list and draw plan. Rust retains installed objects and invokes the renderer. | pass.lsrk |
| particle_report.rs 7–128 | 78/158 (49.4%) | Scoped Reported traversal. K returns the full display time and directs generation lookup, budget rejection, style and geometry. Rust feeds posed records and FX readings to the visitor and publishes places. | pass.lsrk |
| particles.rs 41–186,199–672 | 398/672 (59.2%) | Generation-safe payload allocation. Rust retains per-view rows and FX rings, groups owners, supplies FX shader constants and calls the renderer. K minifies and assembles the particle shader and controls credit, deadlines, history steps, arrival and payload writes. | identity.lsrk |
| pictures.rs 33–255,317–419 | 200/419 (47.7%) | Shared live Shelf subscription. Rust holds the catalogue shared with the uploader. K now owns the sorted picture directory and duplicate check. A snapshot would miss readiness changes. K chooses array, keep, region and pending actions. | subscription.lsrk |
| sync.rs 11–99,124–167,185–460 | 323/460 (70.2%) | Changes-to-Records session with intact payload generations. Rust enumerates owners and performs record edits. K edits and hashes contiguous glyph payloads and directs ordering, pose flags and batching. | identity.lsrk |
| text.rs 19–49,400–439,591–768 | 192/768 (25.0%) | Const evaluation across the K ABI for Glyph and GlyphSetId. K owns computed set lookup, layout, validation, text edits and indexed parts. Registration still uses the live renderer. | glyph.lsrk |
| examples/picture_wait_wasm.rs 11–86 | 20/86 (23.3%) | K orders shelf creation, arrival, renderer, registration, simulation and view setup. Rust retains the live instances and the renderer loan captured by the upload callback. K invokes the vendored asset writers and data hasher to build both files. Both cfg paths run in the overlaid example on the native host. | pass.lsrk |

The named operation in pass.lsrk is the simplest form of an operation
supplied by a foreign caller. The same constraint applies to Pass::draw,
Reported::each_many and the upload passed to Arrival::step. The
subscription probe isolates a callback that a later sync must invoke.
An index into host-managed closures works as a mixed implementation.
Neither observation proves that every operation around a lease must stay
in Rust. The K shader writers, directory, cache and held rows demonstrate
work that can move independently.

### Reproduction

Run `python3 repro/check.py` from the crate with the check environment.
It stages the unchanged renderer types in scratch, then builds the K
files and asks the pinned Rust compiler to project the actual restricted
fields and to invoke a generated binding in a const function. The
negative cases are outside the positive check. On 3214567e and rustc
1.100.1, identity.lsrk passed 2/2 and loans.lsrk passed 1/1 in all
three arms. The former constructs two incompatible payload histories
with identical public index and length and two different clips in the
same slot. The latter demonstrates reuse of a producer number at a
new epoch. The K compiler accepts both counterexamples. The missing
part is the authoritative owner that can validate their identities.
The two negative K cases are staged by the same script. The pass
probe reports LSR0105, “function parameters require a private function.
Export a wrapper with a concrete target”. The subscription field
`ready: fn(u32) -> bool` reports “expected one typed field per line”.
I wanted a callback loan that expires with the foreign call, and a
different, retained subscription with explicit cancellation.

The exact Rust diagnostics from private.rs and constant.rs include

~~~
error[E0616]: field `generation` of struct `PayloadId` is private
error[E0616]: field `renderer` of struct `ClipId` is private
error[E0616]: field `waiting` of struct `Records` is private
error[E0616]: field `registered` of struct `Registrar` is private
error[E0616]: field `rows` of struct `Changes` is private
error[E0616]: field `store` of struct `Reported` is private
error[E0616]: field `collected` of struct `Pass` is private
error[E0616]: field `0` of struct `Shelf` is private
error[E0015]: cannot call non-const function `glyph_set_id` in constant functions
~~~

The original counterparts are render-core/src/producer.rs (PayloadId),
clip.rs (ClipId), producer/sync.rs (Records and Changes),
producer/registrar.rs, report.rs, batch.rs, asset/src/arrival.rs (Shelf)
and game/2d/src/text.rs lines 20–49. The public methods remain usable
through the adapter. Use an upstream owner with validated generation,
disposal and epoch operations before eliminating these tokens.

## Rust-only tests

The 17 rows at rung 0 have no complete per-file input replay.
Ten shared modules and the particle_arrival/wasm.rs helper have no
independent test invocation. The page harness uses the helper’s loop
as an oracle up to the allocation handoff. The Placed size, clip lifecycle and arc
diagnostic cases have no observed K call in particle_content.rs,
screen_hud.rs and sprites.rs. The glyph declaration test in glyph_text.rs
still relies on Rust's shader expansion. particle_readback.rs includes
GPU and particle shader cases. particles.rs rejects invalid FX data
before K installation. The remaining calls into K in these files do
not justify whole-file credit. The original tests and fixtures stay
unchanged, including these 17 files.

### ABI probe for the proposed borrowed view

The negative K files repro/borrow.lsrk and repro/arena.lsrk are
separate from the identity probes. Copy them to scratch and run
`$LASER build borrow.lsrk --lean --release --target=wasm32` and the
same command on arena.lsrk. On 2f0700f0 the former still reports
`borrow.lsrk: K line 2: public record fields require a fixed-width integer`.
The latter reports

~~~
wasm32 clang failed (exit status: 1):
<stdin>:1319:29: error: unknown type name 'LaserArena'
<stdin>:1321:29: error: unknown type name 'LaserArena'
2 errors generated.
~~~

On 9d7587d8 and again on 91ed8193 I reran both commands. The borrowed record still fails
with "public record fields require a fixed-width integer, f32 or f64".
The arena command now gives an explicit diagnostic instead of the
Clang error above.

~~~
error: arena.g2_use: Wasm Arena, Pool and Handle values must stay inside a call. Export a function that operates on caller slices.
~~~

Local arenas now work on Wasm. The exported loan remains blocked.
The native `--emit-abi abi --static-lib arena.a` run succeeds but the
generated Rust file says `// C only. No Rust ABI for g2_use.`.
This is an ergonomic issue for glyph and kerning slices. Independent
output windows work today and the integrated port uses them.


### Compiler and checker transition

During the change to 91ed8193 a previously working Wasm replay
reported "wasm32 Lean certify gate failed (2343/3427 sites
Lean-certified)". Both gm_large_angle and g2_anchor use remainder.
A standalone check of the following file with the updated tool
paths gave "`laser-lean-check` binary not found" during the update.

~~~text
@export_abi
pub fn rem(x: u32) -> u32:
    let y=x%24
    return y
~~~

With the matching checker the standalone file gave LEAN 1/1 and
the original replay gave LEAN 2408/3427 with no source edit.
I discarded the interrupted run. The full check now requires the
same compiler and checker digests at the start and the end.


### Update 6 probes

At 335a4d45 and 3214567e the same borrow.lsrk command reports
`borrow.lsrk: K line 2: public record fields require a fixed-width integer, float, bool or shared record`.
The Wasm arena diagnostic and the native C-only result above reproduce
unchanged. The Rust ABI still accepts separate glyph and kerning windows.
I wanted a checked borrowed view of both windows across a single call,
with explicit ownership of the backing tables between calls. The scalar
windows work for the data. They cannot confer renderer authority.

### Retained HUD rows

A numeric public G2Held works as an exported editable row. The compiler
also produced a Rust mirror with offset and alignment checks. The
first test used `rows.as_slice().take(count)`. It failed with LSR0107
"unknown method take for this receiver" and a second LSR1003 loan
conflict. I wanted the same prefix operation as for scalar slices.
A shared row loan plus an explicit live count passed. The first
build also needed parentheses around the shifted tag and the fixture
needed argument labels. The inserted row stores the instance key offset
and length in a second window. Erasing a key updates displaced offsets.
