# Logical shape exclusions in K

Experimental port of `exact-layout-shapes` at Exact3
`fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`. The public contract is the
two synchronous queries on immutable placed shapes. All distances are
signed i32 raw layout units (64 per pixel). See Exact3 LLP 1186 §5.5.

## Interface and ownership

| Rust item | K counterpart and representation | Owner |
|---|---|---|
| `ShapeOutside` | `ShPlacedShape.kind` and variant fields in a fixed 17-word row | K builds and reads value rows. The caller keeps the immutable input batch alive through each call. |
| `Inset { rect, radii }` | `SH_INSET` (0), x, y, w, h then four width/height pairs clockwise from top left | K normalizes corners per query. |
| `Circle { cx, cy, r }` | `SH_CIRCLE` (1), cx, cy, r | K computes the expanded radius and exact lattice chord. |
| `Ellipse { cx, cy, rx, ry }` | `SH_ELLIPSE` (2), cx, cy, rx, ry | K computes the chord or offset arc. |
| `Polygon { points, even_odd }` | `SH_POLYGON` (3), offset into xy words, vertex count, parity bit | K borrows interleaved i32 coordinates, allocates slab scratch and computes intersections, order, winding and reach. |
| `AlphaMask { width, height, threshold, data }` | `SH_MASK` (4), byte offset, length, threshold, low/high u32 halves of width then height | K bounds dimensions to the data loan and scans row-major u8 runs. |
| `WrapFlow::{Both, Start, End, Clear}` and default | `SH_BOTH` (0, default), `SH_START` (1), `SH_END` (2), `SH_CLEAR` (3) | K clips before applying policy. |
| `PlacedShape { shape, origin, shape_margin, wrap_flow }` | `ShPlacedShape`, row header of kind, origin x, origin y, margin, flow followed by 12 variant words | K checks tags and payload ranges before use. Unused variant words are zero by convention. |
| `PlacedShape::new` | `sh_new` with zero origin and margin and both sides available, `sh_store` writes a row | K value construction, no retained pointer. |
| `free_inline_segments(container_inline, band_top, band_bottom, shapes)` | `sh_free_inline_segments(width, top, bottom, shapes, points, data, edit work)` | K allocates within the u64 work loan, projects, sorts and writes ordered gaps in place. The caller owns the returned prefix until reuse. |
| `next_band_y(y, shapes)` | `sh_next_band_y(y, shapes, points, data)` | K returns the least greater edge as i64. i32 minimum denotes None, one above i32 maximum denotes invalid input. |

Row words are i32 with unsigned offsets and dimensions interpreted by bits.
Value copies can share immutable payloads. The Rust derives for copying,
debugging and comparison require no geometry callbacks. The host supplies
only disjoint backing storage and the invocation. K owns all temporary
indices, reservation, reuse and release. No persistent owner, credits,
cancellation or callbacks cross the return boundary.

A gap packs left in the high 32 bits and right in the low 32. On success
the u64 return is the gap count. A nonzero high word refuses publication.
Status 1 requests more workspace (low word gives the minimum for the failed
reservation), 2 rejects malformed input, 3 means a u32 limit was exceeded.
Discard scratch on any failure or trap and restart the entire query with a
fresh loan. An empty success is distinct from refusal.

A nonpositive width or inverted or empty band returns zero without
reading the rows. For a valid band, plan one word per projected exclusion
plus a final gap slot. A polygon also needs one word per vertex for
ordering and one per breakpoint including duplicates. K reuses that space
on the next shape. The low count in a short response can be smaller than
the final requirement. The driver doubles the loan or uses the reported
minimum, whichever is larger. See [the retry loop](oracle/compare.rs).

## Rebuild and replay

Run in Bash with the lane's pinned compiler and Lean checker, offline Cargo
cache, Clang, wasm-ld, Node and Python 3. The measurements use macOS
`/usr/bin/time -l`. Start in the lane root.

```bash
source "$PWD/lane-env.sh"
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
export npm_config_cache="$TMPDIR/npm" npm_config_offline=true npm_config_update_notifier=false
mkdir -p "$TMPDIR"
cd "$LANE_ROOT/laser/examples/exact3/layout/shapes"
python3 oracle/reference.py
bash oracle/check.sh
python3 oracle/mutations.py
python3 oracle/measure.py
cd "$LANE_ROOT/laser"
npm run check
```

[reference.py](oracle/reference.py) copies the unchanged Rust crates
and selects their pinned lock entries for offline locked release builds.
[check.sh](oracle/check.sh) joins the K files in dependency order so
records retain their types. It leaves the reusable module in
`scratch/library.lsrk` and the test module in `scratch/shapes.lsrk`.
The exact verification reports, generated bindings, C, Wasm, test
binaries and replay inputs stay in scratch.

[compare.rs](oracle/compare.rs), [bench.rs](oracle/bench.rs) and
[replay.mjs](oracle/replay.mjs) are oracle and measurement scaffolding.
The driver serializes fields from the same fixture into the K row layout.
It compares all returned endpoints in order and each next edge at both
band boundaries, then writes the Rust expectations for Node.
[mutations.py](oracle/mutations.py) builds one edited copy at a time
and requires an execution failure at an assertion. [measure.py](oracle/measure.py)
uses the normal optimized binary and writes `scratch/samples.csv`.
See [research.md](research.md) and the [saved baseline](oracle/samples.csv).
