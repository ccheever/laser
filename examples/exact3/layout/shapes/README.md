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
disjoint backing storage, marshals the fields and invokes K. K owns all temporary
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

Start in the lane root. The pinned toolchain needs the Lean checker,
offline Cargo cache, Clang, wasm-ld, Node and Python 3. The separate
benchmark uses macOS `/usr/bin/time -l`.

```bash
source "$PWD/lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/layout/shapes"
./check.sh
./check.sh bench
```

[check.sh](check.sh) runs the following stages in scratch. A successful
run writes [evidence.json](evidence.json) here. The benchmark prints one
pair of samples and leaves the evidence alone.

1. [reference.py](oracle/reference.py) copies unchanged shapes and unit
   crates with their pinned Cargo entries and runs the seven original
   tests. [harvest.sh](oracle/harvest.sh) builds the Rust-only mode of
   [compare.rs](oracle/compare.rs). The original test functions run with
   both query names intercepted to record the arguments. The harness
   asks unmodified Rust for all answers. For a single edge call it also
   queries a one-unit band at that cursor, saturating at the upper bound.
2. The [32 checked-in calls](oracle/fixtures.jsonl) cover all seven cases.
   Each JSON line contains width, top, bottom, row words, xy words, mask
   bytes, both next-edge answers and ordered gap pairs. The expanded
   corpus includes extreme values, seeded random inputs and benchmark
   inputs. Regenerate it in `scratch/cases.jsonl` with the same command.
   [vectors.py](oracle/vectors.py) encodes every line in little-endian
   form for [K replay](oracle/vectors.lsrk) under `laser test`.
3. K checks the existing nine tests and the harness runs 41 source
   mutations. Lean verifies library and test builds for both targets.
   [The adapter](oracle/adapter/lib.rs) replaces the entire shapes source
   directory in a second scratch workspace. It reuses only the public
   Rust data declarations, marshals rows, and calls K for constructor
   defaults and both queries. It grows backing storage on capacity
   refusal. Inputs beyond the K slice limit cannot fit the Rust adapter
   and cause a panic. The Rust signatures have no refusal channel.
   The original test files and all layout-block tests stay unchanged.
4. Native and Node replay the corpus in normal and forced builds.
   Native checks retry and guarding words. Node checks every published
   word and a trailing canary. The repository gate runs offline.

[The layout-unit snapshot](vendor/unit/SNAPSHOT) identifies the merged
commit containing the unchanged [vendored file](vendor/unit/lib.lsrk).
The shared shape records are in [model.lsrk](model.lsrk). The join order
is in [check.sh](check.sh). Use `scratch/library.lsrk` for the library
alone. Its core needs no host operations beyond access to the loans.

## Scaffolding excluded from coverage

The adapter contains 89 Rust lines plus the 75-line shared
[batch encoder](oracle/batch.rs). Its workspace and runner add 78 lines.
The rest of the oracle and evidence harness has 858 lines, including 456
Rust lines for comparison and measurement. The top-level driver has 62
lines. These counts exclude data, generated bindings, the copied type
declarations and vendored K. [Coverage](coverage.csv) counts the four
assigned files alone. See [research.md](research.md) for limitations.
