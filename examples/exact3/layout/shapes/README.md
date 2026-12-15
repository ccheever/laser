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

Run the following commands in this crate in a Laser clone. Set `LASER`
and `LASER_LEAN_CHECK` to the compiler and Lean checker. Set `RUST_TREE`
to the pinned Exact3 tree or let it default to `EXACT3_BASE`. The
environment supplies `K_PIN` (or `LASER_PIN`), `EXACT3_PIN` and
`RUSTUP_TOOLCHAIN`. The check reads the required toolchain version from
the tree and records the actual Rust and Cargo versions, compiler pin and
compiler binary digest in [evidence.json](evidence.json). The full check
needs the offline Cargo cache, Clang, wasm-ld, Node, npm, shasum, Git
and Python 3.9 or later.

```bash
./check.sh k      # native and Wasm libraries and private tests without a Rust tree
./check.sh        # differential, mutations, integration and repository gate
./check.sh bench  # one pair of optimized timings and process RSS
```

Set `CARGO_TARGET_DIR` and `LASER_CACHE_DIR` to retain results in
specific directories. Otherwise the script creates temporary build
storage. The joined library, generated ABI and logs live under
`$CARGO_TARGET_DIR/shapes-check`. [join.sh](oracle/join.sh) always
assembles the same committed K sources. [model.lsrk](model.lsrk) owns
the declarations. [layout-unit](vendor/unit/SNAPSHOT) supplies raw
values and pixel scale. [roots.lsrk](vendor/base/libm/roots.lsrk)
is an unchanged copy of the shared libm implementation at the
[recorded revision](vendor/base/libm/SNAPSHOT).

### Reference and checks

1. [reference.py](oracle/reference.py) runs the unchanged Rust tests
   and builds two copies in a locked, offline dependency closure. The
   numerical oracle calls libm 0.2.16 for hypot and sqrt. The unmodified
   package supplies separate platform measurements. [link.py](oracle/link.py)
   reads Cargo artifact messages to locate every rlib.
2. [The driver](oracle/compare.rs) captures all 32 calls from the seven
   test functions, checks the [original inputs](oracle/fixtures.jsonl)
   together with [eight tangent regressions](oracle/polygons.jsonl)
   and [three horizontal cases](oracle/horizontal.jsonl), then adds boundary
   and seeded inputs. Each JSON line holds width, band bounds, row
   words, point coordinates, mask bytes, both edge answers and ordered
   free segments. [vectors.py](oracle/vectors.py) encodes the full
   stream into temporary test batches for three-arm [K replay](oracle/vectors.lsrk).
   The library itself needs no generated tables.
3. Native and Wasm release and forced replays compare all returned
   integers, retry from zero and protect both ends of the work loan.
   The native release driver adds two targeted polygon families and
   [direct arithmetic checks](oracle/hypot_check.rs). NaNs compare by
   class. All other float results compare bit for bit, including signed
   zero. Platform differences are measured separately from K equality.
4. [The mutation gate](oracle/mutations.py) requires a successful Lean
   build followed by an execution assertion for each edit. The wider
   kmutate campaign, original line numbers and recheck commands appear
   in [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md).
5. [The adapter](oracle/adapter/lib.rs) replaces the shapes source
   directory in a separate scratch workspace, retaining only public Rust
   type declarations. K supplies constructor defaults and both queries.
   Rust allocates the buffers and retries on refusal. A trap, malformed
   input or unrepresentable u32 size panics because the Rust signatures
   provide no refusal channel. The original shape and layout-block tests
   remain unchanged. [Three bypasses](oracle/adapter/bypass.py) must each
   fail an original assertion. The repository gate runs offline in a Git clone.
   A source export lacks the index needed by npm checks, so evidence
   names that skipped step.

## Scaffolding excluded from coverage

The adapter has 90 Rust lines plus the 75-line shared
[batch encoder](oracle/batch.rs). Workspace, runner and bypass checks add 110 lines.
The other oracle files contain 1,435 code lines, including 822 Rust
lines. The top-level driver has 92 lines. Counts exclude vector data,
generated bindings, copied declarations and vendored K. The
[ledger](coverage.csv) counts only the four assigned Rust files.
