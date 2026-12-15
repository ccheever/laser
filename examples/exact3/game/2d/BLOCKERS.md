# game-2d

## Friction

- Wasm emits a standalone file. Passing --emit-abi returned
  "wasm32 builds produce a Wasm module, not native artifacts".
  Use plain --target=wasm32 and the laser_ prefix on exports.
- The native public integer import cannot express the shared Rust
  Producer and its borrowed render store. The current work uses scalar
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
wasm-ld: error: /Users/ccheever/k-port/lanes/game-2d/scratch/--574c6e.o: undefined symbol: __multi3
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

### Required upstream operations

game/render-core/src/producer.rs makes four fields besides index part
of PayloadId. Even putting the bytes into K cannot replace the private
renderer and generation fields with an index. The shared K types, schedule, mirror and dirty-range code do not yet
implement Producer, Records, Registrar, Changes or Reported. This stops whole-owner integration of sync, pending waits,
view lifetime, particle history and drawing at this snapshot. Rust
retains whole tokens. A K command stream plus a host token table can
cover more operations until upstream owners exist. Do not count
fixtures that still depend on that implementation as fully replayed.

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

### Portable ownership of retained rows

The following standalone file builds on native with the C export. The
Wasm build fails with compiler 378c10b8. A successful archive does not
establish a usable Rust binding. The coordinator's workaround 05 also
warns against exporting arenas.

~~~
@export_abi
pub fn g2_use(a: Arena[u32]) -> u32:
	return a.len

$LASER build arena.lsrk --lean --release --emit-abi arena_abi --static-lib arena.a
$LASER build arena.lsrk --lean --release --target=wasm32
wasm32 clang failed (exit status: 1):
<stdin>:1306:29: error: unknown type name 'LaserArena'
 1306 | uint32_t laser_g2_use(const LaserArena * l_0, uint32_t *out_ret);
      |                             ^
<stdin>:1308:29: error: unknown type name 'LaserArena'
 1308 | uint32_t laser_g2_use(const LaserArena * l_0, uint32_t *out_ret) {
      |                             ^
2 errors generated.
~~~

In sync.rs the store is a Vec of (PayloadId, [u8; PAYLOAD]). In late.rs
it is an Rc of a RefCell of maps keyed by Scope and PayloadId. K needs
to retain rows and return a scoped view that cannot outlive a generation.
The adapter lends slices per call. K decides to wait, overwrite, cancel
and clear. Rust performs those requests and retains the map. A separate
table of host capabilities and K indices would require a protocol for
identity, invalidation on view disposal, ordering and release. The
current producer does not publish such a table.

### Ownership still required by file

- In lib, sync, shapes, numbers and hud, constructors and look registration
  are tied to the core component registry. Renderer methods borrow
  Changes and Records for updates, clip lifetimes and drawing. In report,
  pixel and particle_report the remaining camera projection, per-owner
  enumeration and publication use ViewMath and Reported. The missing
  renderer files include producer.rs, records.rs, report.rs and
  frame/report.rs in the local render-core coverage manifest.
- In atlas, font and text the host-facing constructors still return Rust
  objects with Vec storage or typed references. Raster and glyph data,
  layout and table construction are checked into K. Retaining the
  prepared buffers without copying still requires a compatible lifetime
  and release scheme. Rust also retains the text parts and glyph cache.
- In pictures, late, layers and particles a running shelf, a renderer,
  history and view disposal share live tokens. Asset lookup and FX
  calculations exist in the provider snapshots. They do not provide the
  lifecycle for the Rust renderer. Keeping a stale token after removal
  or treating an index alone as identity would be a correctness bug.
- In shader, K schedules the two callbacks and optional patches.
  Dynamic Rust extensions still take and return an owned String. Rust
  allocates the output and calls the extensions. In refusal, core
  Argument text handles, debug sentence formatting and panic delivery
  remain Rust. The ordinary and seeded delivery probes cover the codes
  and argument sequence.
- The three packet examples still need their scene, framebuffer and
  page lifetime. picture_wait_wasm runs a Game with a real Sim, View,
  Shelf and Renderer. It has no independent packet routine. The text
  hash examples leave console and export mechanics to the host.
- Tests stay in Rust. The 11 shared fixture and host modules have no
  independent replay. Three cases exercise the renderer or a diagnostic
  without any 2D call. Five mixed files have unproved inputs beyond K
  setup or provider calls. See coverage.csv for the individual files.

These are limits on whole-file credit at this revision. More transitions
can move to K using indexed requests while the host owns the tokens.
The two compiler examples do not establish that all possible K storage
designs are blocked.
