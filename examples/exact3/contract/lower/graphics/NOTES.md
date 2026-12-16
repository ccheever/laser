# Graphics integration

Use `sources.txt` in order. The shared base and num definitions precede
the vendored color and motion modules. The root join already deduplicates
their shared paths. `base.txt` requests table for styles' fold index.
The standalone check selects reachable declarations in the same order.

## For the lead

No change to types.lsrk. `oracle/adapter/install.py` exposes `install(lower)`
for a scratch crate's src directory. It expects `cl_ffi` bindings for
the joined library. Install on the pinned SVG and symbol source files.
The standalone harness separately installs the shared styles graph
and modes 0 and 3. Skip that step when styles is already installed.
Sharing owns the decision memo and icon use belongs to the lowering job.
No dynamic bytecode is emitted here. Computed expressions retain their
syntax for the next lowering stage.

The motion paths also reach params' folded tokens, values' edit clauses
and foundation's renamed-token table. The aggregate can resolve them
after concatenation. Keep those sources in the joined build. All nine
local base files match snapshot 007. Run with a 256 KiB Wasm test stack
for local keyframe test arrays. Production accepts that storage by loan.

### Keyframe requests at svg.rs 419 and 459

Line 419 needs no graphics change. The adapter calls
`crate::keyframes::constant` and passes K only its folded text and a
constant bit. In the joined crate that call goes through the styles
fold service. Supply the index lookup with source 0 there, and every
keyframe declaration gets it.

Line 459 is not done, because no K intern pool exists. `cl_svg_frame_attr`
still reads the byte projection of `self.theme` through
`cl_styles_tokens`. `cl_theme_find` matches interned word IDs, but the K
splitter yields component bytes. The shared modules hold no byte-to-ID
pool that K can query. The smallest change that makes K own the lookup:

    pub fn cl_pool_find(pool: ClPool, bytes: Arena[u8], spans: Arena[u32], word: Slice[u8]) -> u32
    pub fn cl_pool_text(pool: ClPool, bytes: Arena[u8], spans: Arena[u32], id: u32, edit dst: Slice[u8]) -> u32

The job would hold these arenas with the `ClThemeStore` in one generation.
Graphics then replaces the theme bytes in `cl_svg_frames` with the store,
its two arenas and the pool. It finds each nonempty component, refuses
when `cl_theme_count` is positive and copies `cl_theme_value` with mode
4294967295. The splitter and the diagnostic text stay unchanged. Until a
pool lands, the byte projection keeps current behaviour. 2,684 vectors
cover it.

## Standalone audit

The harness writes to `$CARGO_TARGET_DIR/graphics`. It also fills the
empty evidence slot in the lead's staged copy. The live probes wrap
the generated ABI in scratch. The reference helpers are present only
for the post-suite differential test. The production install entry and
shared record layout have not changed. Both symbol and choice projections
require aligned child offsets before K reads the next row.
