# Joining exact-kernel-style

The lead owns groups 01 and 19, the frozen [types](types.lsrk), [public map](README.md),
vendor snapshots, check.sh and the crate-wide evidence and coverage. One writer per
other group. Each writer owns only their K files, oracle/gNN/ and oracle/adapter/gNN/.
Supply coverage rows and a source order there for the lead to merge. Name sibling K
files after their Rust path below with the src/ prefix dropped, slashes replaced by
underscores and the suffix changed to .lsrk. Split at feature boundaries under
1,500 lines. No second writer or alternate type file.

## Contract v1

Use Ks for types, ks_ for functions and KS_ for constants. Use the README names.
Import each plain record by name from "types.lsrk" on native builds. This file
contains declarations only, all public integer fields. Treat these records as
data. Each accepting function checks tags, offsets and domain invariants, and
only the owning module mints private live handles. A sum is a checked u32 tag
with payload fields or an index into the owner's typed arena. Use zero-based
Rust declaration order unless the schema or wire specifies explicit codes.
The type of a field selects its namespace. Absent references are 4294967295.
A scalar option with all bit patterns in use gets a separate presence word.
Booleans use 0 and 1. Keep float payloads as u32 or u64 bits across codecs.

Pass scalars, Slice[u8] UTF-8 and Slice[u32] or Slice[u64] words across native
function boundaries. Use edit slices for exclusive output. For a record crossing
that boundary use one word per field in declaration order, zero-extend unsigned
values and sign-extend signed ones. Use u64 words if any field is 64 bits.
Inside the joined build use records directly. KsSpan counts items or bytes
within its owner's buffer. Validate UTF-8 on admission and check first against
length before subtracting. Never retain borrowed slices.

KsResult.status uses 0 success, 1 capacity, 2 invalid, 3 stale, 4 canceled.
Report consumed input, published count, unused slots and total bytes needed.
A domain refusal supplies KsError with domain 1 style, 2 decode or 3 value,
variant ordinal in tag and original shortfall or row. Preflight an atomic edit,
reserve staging storage and acquire all children before swapping. Release staged
holds on ordinary refusal or cancellation. Only published work survives. Retry
from the committed cursor. On trap abandon the unpublished job, charge unknown.
An atomic scalar parser may instead return an out-of-domain sentinel with
no edits on refusal. No application code reads padding.

Native sibling imports remove repeated layout definitions. Record calls, private
sum and arena operations within one owner, the host owner builder, laser test
and standalone Wasm still use a scratch join. Include each needed vendor source
once in its published order, types.lsrk once, then group files in dependency
order, stripping only resolved sibling imports. Keep owner internals private.
Foundational declarations and table operations precede row handlers. Late-bound
dispatch calls in 03 and 16 are linked with 17, avoiding a recursive module
graph. Implement each handler against input records in parallel. Where a body
is pending, isolate the smallest K substitute in the group and record it in
research. No substitute may earn coverage for the missing body.

## Lifetime and authority

| K owner | Publication and release |
|---|---|
| Parser or formatter call | Borrows validated bytes and exclusive output. Owns temporary token, number, path, geometry, track, stop and text buffers. Publish copied scalars or a complete prefix to the caller. Drop temporary storage on every exit. |
| Schema builder | Owns parsed tables, validation, row layout, code generation and diagnostics. Issues file reads and writes via KsRequest. The host performs the indicated operation and returns bytes or failure. Publish only a complete artifact. Drop buffers on abort. |
| Property list and decorations | Own sorted entries and source-ordered spans. Inline short strings, retain shared long UTF-8 before replacement and release on removal, clear or final drop. Transfer displaced values to the caller. |
| Style snapshot | Owns mask and written words, immutable row blocks, relative rows, animation references, wide keep and calculation holds. Store payloads by type. Retain on share, detach before edit, release old payloads only after commit. Environment owns copied segments, fonts, screen and region tables. |
| Comparison table | Owns keys, ID index, canonical bytes and trees or detached text. Serialize edits to both indexes. Last release checks identity before unlinking. Never remove a replacement under the same key. |
| Color table | Owns slots, generations, intern counters, holds, batches and marks. Protect recent and in-flight slots through GRACE and SPAN. Sweep only unmarked, eligible slots. Thread exit closes its batches. Values snapshots hold their own colors until retired. |
| Style session | Owns role replacements, reports, link flags, accent, theme and profile scopes. Keep the new wide set before publishing a generation. Restore previous scopes in reverse order. K requests thread identity, synchronization or atomic reservation where needed. Host only transports or executes requests. |
| Tree | Owns node index, props, child and root lists, document style, environment and resolved caches. Publish a checked graph then expose generation-scoped reads. Invalidate caches at changes, release all holds on retirement. |
| Codec call | Owns byte cursor, scratch patch and errors. Preserve truncation detail and read order. Publish decoded rows only after validation. On failure release all staged children. The caller owns the committed destination. |

## Writers in dependency order

| Group | Needs | Rust files relative to kernel/style | Interface to other groups |
|---|---|---|---|
| 01 values | – | `src/ratio.rs`, `src/position_try.rs`, `src/style/viewport.rs` | Parse CSS into KsAspectRatio, ordered attempt bytes and checked KsViewportLength. Export preferred ratio bits, canonical writers and screen-aware viewport basis. Lead also supplies the numeric pixel-token helper to 17. |
| 02 properties | – | `src/props.rs`, `src/control.rs`, `src/decorations.rs` | KsPropList set/remove returns old KsPropValue. Read controls, label bounds, ranges and progress by value. Apply KsSpanEdit to UTF-16 boundaries and publish ordered KsDecorationSpan rows. |
| 03 storage | – | `build.rs`, `build/codec.rs`, `build/cold.rs`, `build/rare.rs`, `build/validate.rs`, `src/generated.rs`, `src/error.rs` | Read schema bytes, emit layout, default and dispatch tables in StyleId order. Supply KsStyleProps storage, copy-on-write groups, masks, KsError and validation hooks. Bind row-specific calls after 17. |
| 04 environment | 01 03 | `src/style/env.rs`, `src/style/cells.rs` | Construct KsEnv with segment, region and screen tables. Parse, resolve, encode and format environmental dimensions. Return refusal codes or a value. Apply cell rounding to editable rows. |
| 05 calc | 01 04 | `src/style/intern.rs`, `src/style/calc/mod.rs`, `src/style/calc/owner.rs`, `src/style/calc/parse.rs`, `src/style/calc/simplify.rs`, `src/style/calc/substitute.rs`, `src/style/calc/text.rs`, `src/style/calc/wire.rs` | Build and simplify bounded KsCalcNode trees. Intern comparisons by canonical bytes. Expose acquire, resolve, substitute, text, wire, release. Preserve detached entries. |
| 06 shapes | 01 | `src/corner.rs`, `src/corner/tests.rs`, `src/shape.rs`, `src/clip.rs` | Parse and write corners, shapes and clips. Expand shorthand, evaluate geometry, return path spans or local references. Import SVG commands from vendor. |
| 07 timelines | 01 | `src/timeline.rs`, `src/timeline/range.rs`, `src/timeline/scroll.rs` | Return KsDragTimeline, KsAnimationTimeline, KsTimelineScope, KsAnimationRange, scroll names and inset offsets. Resolve range endpoints against geometry. |
| 08 colors | 03 | `src/style/color_parse.rs`, `src/style/profiled.rs`, `src/style/wide.rs`, `src/style/wide/marks.rs`, `src/style/wide/reclaim.rs` | Parse legacy and profiled colors, maintain KsWideSlot, snapshot lookup, batch, mark, settle and sweep. Visitor reads typed references in 03 rows. |
| 09 roles | 08 | `src/style/roles.rs`, `src/style/roles/session.rs` | Publish role tables and generation. Resolve names, overrides, platform colors, scoped accent and reports to KsColorValue. Consume theme overrides by slice. |
| 10 grid | 03 05 | `src/style/grid.rs`, `src/style/grid/parse.rs` | Parse, validate and serialize KsGridTracks and KsGridPlacement. Decode and encode row groups with explicit offsets and wire errors. |
| 11 svg | 04 05 08 | `src/svg/mod.rs`, `src/svg/filter.rs`, `src/svg/length.rs`, `src/svg/path.rs`, `src/svg/shape.rs`, `src/svg/transform.rs` | Resolve paint, filters, attribute lists, transforms, paths and geometry from vendor and KsViewport. Publish ordered shape command spans. |
| 12 gradients | 08 09 | `src/gradient.rs`, `src/gradient/placed.rs`, `src/gradient/tests.rs` | Parse layers, canonicalize stops and interpolation, resolve per appearance and emit placed geometry, colors, CSS and patch payloads. |
| 13 effects | 06 08 09 11 | `src/style/backdrop.rs`, `src/style/border.rs`, `src/style/effects.rs`, `src/style/shadow.rs`, `src/style/space.rs`, `src/style/stroke.rs`, `src/style/symbols.rs` | Resolve shades, grammar switches, palettes, stroke, ordered filters, rotations and shadows. Return KsRowValue plus payload ranges. |
| 14 text | 03 04 | `src/mono_text.rs`, `src/style/decoration.rs`, `src/style/decoration_tests.rs`, `src/style/features.rs`, `src/style/variations.rs`, `src/style/snap.rs`, `src/style/touch_action_tests.rs` | Project KsTextRows and KsParagraphRows, measure KsToken into KsMonoLine. Expose schema-backed font, snap, decoration and touch tags. |
| 15 lengths | 04 05 09 13 14 | `src/style/metrics.rs`, `src/style/theme.rs`, `src/style/theme/typeface.rs`, `src/style/scale.rs`, `src/style/relative.rs`, `src/style/relative/wire.rs` | Resolve named scales, metrics, typefaces and theme tokens. Prepare and replace relative entries, resolve at font and root sizes, read and write retained units. |
| 16 wire | 03 05 07 10 11 12 13 15 | `src/wire/mod.rs`, `src/wire/animation.rs`, `src/wire/codec.rs`, `src/row_json.rs` | KsReader and KsWriter handle offsets, shortfall and ordered patch and animation bytes. Emit canonical row JSON. Supply scalar primitives before joining complex calls. |
| 17 rows | 01–16 | `src/style.rs`, `src/style/css.rs`, `src/style/finite.rs`, `src/style/finite_tests.rs`, `src/style/sides.rs` | Route StyleValue and RowValue tags to handlers. Resolve dimensions, line heights and colors, expand shorthands, check finiteness, wire up 03 dispatch and link bits. |
| 18 tree | 02 03 17 | `src/style_tree.rs` | Consume KsStyleOp in order. Publish indexed nodes and roots, inherited and resolved snapshots and per-node views. Retire replaced tables. |
| 19 integration | 01–18 | `src/lib.rs`, `tests/grammar_and_recursion.rs` | Lead binds reexports, diagnostic requests, joined library, adapters, cross-group tests and final evidence. |

## Acceptance

Check the real Rust oracle against each implemented call, including refusal,
order and retry. Require Lean, three-arm replay and actual seeded mismatches.
Use a disposable overlay to run all unmodified style and exact-svg-file tests
against the K bodies. Keep the reference unchanged. A green partial overlay
earns no crate-wide result. Build and run the portable Wasm surface.

The first timing workload is ordered CSS fallback parsing with accepted and
rejected attempts, including duplicate flips and canonical output. Measure
release Rust and K over identical inputs and compare every output before
timing. Alternate order after warmup, include a Rust control and keep raw
paired durations and peak process RSS. Report the paired median as descriptive
evidence. This shared-machine experiment makes no replacement decision.
