# exact-vector in Laser K

## Interface plan at fa6a2bcc

This table maps the intended surface. [Coverage](coverage.csv) tracks which parts actually run.
K borrows input slices for one call. The named owner controls mutation, logical
length, capacity checks, publication and release. A failed capacity check leaves
the unpublished suffix invalid. Discard scratch on traps. Indices are u32 and
byte totals are u64. Strings cross as validated UTF-8. Fields and variants keep
their source names or occupy ordered slots with those meanings. Reexports
refer to the defining row. Rust under oracle is test scaffolding only.

The host supplies plan tables and raw expression bytes. K must classify
bindings and build ordered records and diagnostics before publishing bytes.
Row sites become relative before deduplication. The typed wire encoder owns UTF-8 and variant tags.
The independent serde Serialize surface still uses the Rust derives.


### src/lib.rs

| Rust | Planned K | State owner |
|---|---|---|
| `lower` | `vector_lower` | catalogue publisher |
| `record` | `vector_record` | catalogue publisher |
| `bake` | `vector_bake` | catalogue publisher |

### src/lower.rs

| Rust | Planned K | State owner |
|---|---|---|
| `Lowered` | `vector_Lowered` | lowering pass per SVG root |
| `Refusal` | `vector_Refusal` | lowering pass per SVG root |
| `lower_plan` | `vector_lower_plan` | lowering pass per SVG root |
| `REFUSED` | `vector_REFUSED` | lowering pass per SVG root |
| `template` | `vector_template` | lowering pass per SVG root |
| Lowered | site, test_id, size, node_ids, record | lowering pass per SVG root |
| Refusal | site, binding, what, fix | lowering pass per SVG root |

### src/record.rs

| Rust | Planned K | State owner |
|---|---|---|
| `Record` | `vector_Record` | record builder or checked wire cursor |
| `Align` | `vector_Align` | record builder or checked wire cursor |
| `Node` | `vector_Node` | record builder or checked wire cursor |
| `Shape` | `vector_Shape` | record builder or checked wire cursor |
| `Geometry` | `vector_Geometry` | record builder or checked wire cursor |
| `Seg` | `vector_Seg` | record builder or checked wire cursor |
| `Paint` | `vector_Paint` | record builder or checked wire cursor |
| `Cap` | `vector_Cap` | record builder or checked wire cursor |
| `Join` | `vector_Join` | record builder or checked wire cursor |
| `Row` | `vector_Row` | record builder or checked wire cursor |
| `Dynamic` | `vector_Dynamic` | record builder or checked wire cursor |
| `Geometry::segments` | `vector_geometry_segments` | record builder or checked wire cursor |
| `encode` | `vector_encode` | record builder or checked wire cursor |
| `try_encode` | `vector_try_encode` | record builder or checked wire cursor |
| `RUNTIME_MAX_NODES` | `vector_RUNTIME_MAX_NODES` | record builder or checked wire cursor |
| `RUNTIME_MAX_SEGMENTS` | `vector_RUNTIME_MAX_SEGMENTS` | record builder or checked wire cursor |
| `RUNTIME_MAX_DEPTH` | `vector_RUNTIME_MAX_DEPTH` | record builder or checked wire cursor |
| `RUNTIME_MAX_WIRE_BYTES` | `vector_RUNTIME_MAX_WIRE_BYTES` | record builder or checked wire cursor |
| `RUNTIME_MAX_COMPUTED_DASHES` | `vector_RUNTIME_MAX_COMPUTED_DASHES` | record builder or checked wire cursor |
| `RUNTIME_MIN_DASH_PERIOD` | `vector_RUNTIME_MIN_DASH_PERIOD` | record builder or checked wire cursor |
| `RUNTIME_MAX_COORD` | `vector_RUNTIME_MAX_COORD` | record builder or checked wire cursor |
| `RUNTIME_MAX_STROKE_WIDTH` | `vector_RUNTIME_MAX_STROKE_WIDTH` | record builder or checked wire cursor |
| `RUNTIME_MAX_MITER_LIMIT` | `vector_RUNTIME_MAX_MITER_LIMIT` | record builder or checked wire cursor |
| `estimate_path_length` | `vector_estimate_path_length` | record builder or checked wire cursor |
| `check_dash_budget` | `vector_check_dash_budget` | record builder or checked wire cursor |
| `validate_runtime_wire` | `vector_validate_runtime_wire` | record builder or checked wire cursor |
| `decode_runtime` | `vector_decode_runtime` | record builder or checked wire cursor |
| Record | view_box, align, slice, label, nodes, rows | record builder or checked wire cursor |
| Align | None, Fit | record builder or checked wire cursor |
| Node | parent, transform, opacity, shape | record builder or checked wire cursor |
| Shape | geometry, fill, fill_opacity, even_odd, stroke, stroke_opacity, width, cap, join, miter, dashes, dash_offset | record builder or checked wire cursor |
| Geometry | Path, Ellipse, Rect | record builder or checked wire cursor |
| Seg | Move, Line, Cubic, Close | record builder or checked wire cursor |
| Paint | None, Current, Color, Row | record builder or checked wire cursor |
| Cap | Butt, Round, Square | record builder or checked wire cursor |
| Join | Miter, Round, Bevel | record builder or checked wire cursor |
| Row | site, what | record builder or checked wire cursor |
| Dynamic | Fill, Stroke, Color | record builder or checked wire cursor |

## Replay

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, K_PIN (or LASER_PIN) and RUSTUP_TOOLCHAIN set. Use
RUST_TREE or EXACT3_BASE for the pinned Exact3 checkout. For an archive
without Git metadata, set EXACT3_PIN. The tool versions actually used
are in [evidence.json](evidence.json). The pinned Rust toolchain is
1.100.1. Run `./check.sh build` to build the native static library and
Wasm using just the committed sources and compiler tools.

Checks use Cargo offline and locked, with dependency paths from its
artifact messages. Both the reference and integration workspaces are
scratch copies. The reference routes platform math to libm 0.2.16 and
records the platform result on the same operands. The adapter tests
run against a separate copy with the original tests. Fresh reference
vectors must match `oracle/vectors.tsv.gz` decompressed. K replays them
on optimized native, ASan/UBSan, Pilot and Wasm. Numeric NaNs compare
by class. Other floating results and raw encoding payloads compare
bit for bit, including signed zeros. The platform comparison records
input count, differing results, class mismatches and maximum ULP distance.

After success the new evidence is in
`$CARGO_TARGET_DIR/port-vector/evidence.json`. To refresh the tracked
copy after reviewing the run, copy that file here. Running the check
does not edit the checkout.

`./check.sh bench` runs a single pair of measurements.

### Audit checks

The full check compares one million seeded inputs per reader listed in
`native_differential`. A mismatch stops the run and prints the diagnostic.
See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the cases and limits.

`oracle/probe.rs` runs first against the original API in the reference
workspace. The same calls in an extra unit test of the overlay must give
the same answers. No existing tests are replaced. The total for the
crate in rung 3 includes this one additional test.

The binding instrumentation in `oracle/trace.py` and `oracle/trace.rs`
records a witness only after the K call succeeds. Each entry in
`oracle/entries.txt` identifies a function and its caller in the pinned
overlay. An edit that moves a call requires reviewing the new locations
in `observed.txt` under the work directory. A missing or extra site
fails the check. Each site is also tested with an early return using a
test binary and test name observed in the current run. The check requires
the fault to execute and the missing call to be detected, even when
a test would accept the stub value.

Both build modes compare vendored base and libm files against snapshot
006 under `../base/snapshot`. Keep that sibling directory when extracting
an archive. Library builds need no reference source.

## Record tape

vector_decode_runtime writes u32 words. High return word gives the required
length on success and short output. Low word gives status, with 1–22 indexed
by ERRORS in oracle/fixture.rs, 23 short output, 24 invalid tape, 25–30 wire
limits in node, row, label, sentinel, dash, path order, 31 output overflow.
Discard the scratch on refusal. The header holds flags, alignment, counts,
optional box and a length-prefixed optional byte label. Nodes carry parent
(65535 root, 65536 forbidden Some), kind, transform presence, optional six
coefficients and opacity. Shapes add fill triple (wire tag and two words),
fill opacity, winding, stroke triple, width, cap, join, miter, dash count
and values, offset, stroke opacity and geometry. Paths interleave verbs
and coordinates after the count. Rows are site and channel pairs.
All floats occupy raw binary32 words. vector_try_encode consumes that layout.

## Current interface and integration

The partial implementation accepts lowered word tapes. vector_bake consumes
(root site, word count, tape) entries and a separate refusal stream of
(site, length-prefixed what, length-prefixed fix). Status 32 publishes a
UTF-8 error in place of bytes. vector_encode_error renders a wire refusal
from its code and high-word count. vector_geometry_segments accepts a
kind followed by a geometry payload. It emits a count and tagged segments.
vector_estimate_path_length and vector_check_dash_budget handle the runtime
budget. Serde and recursive region traversal still run in Rust.

The adapter replaces the catalogue function and the record implementation
in a scratch checkout. Generated bindings live in a separate rlib. The
original structs retain their Serialize derivations. The adapter converts
Rust structures to and from the K tape, including enum discriminants.
The script runs exact-vector and exact-sdui-host with unchanged tests.

The integrated lower.rs overlay forwards view_box and dashes to
vector_lengths (u32 f32 payloads with status 255 for invalid), length
to vector_length or vector_numeric_length and aspect to vector_aspect.
The latter returns alignment 0–9 with bit 4 for slice.

The adapter projects each live plan node to three u32 words for
vector_plan_index. Parent is a site or 0xffffffff, then order and node
type. K returns the SVG root sites, offsets and children, sorted within
each sibling range by order and then site. It uses one temporary site
per node. The caller discards all scratch on 0xffffffff. vector_constant
reads one literal instruction and Return. Tags 0 through 3 mean bound,
number bits, boolean and borrowed string ID. vector_dynamic_row uses
three zeroed words per site, per SVG root. The low 16 bits give the
row and the high bits select reuse, publish, first overflow or repeated
overflow. Rust still traverses regions, resolves bindings and inherited
paint, invokes arbitrary path rewrites and collects plan diagnostics.

The shape and transform adapters also run on the Rust callers' actual
inputs. vector_transform returns invalid (0), identity (1), or a matrix
(2) in six binary32 words. vector_lower_shape takes circle, ellipse,
rect, line, polyline and polygon as 1–6. The six optional length slots
are x, y, width, height, rx and ry, with all ones for absent. A circle
uses the width slot for radius. A line takes x1, y1, x2 and y2. Polyline
and polygon take points text. Output starts with the geometry kind.
A zero length omits the shape. Both calls use 0xfffffffe for insufficient
scratch. vector_path_data returns a segment tape, and vector_template
assembles an icon record from bounds and semicolon-separated paths.
For those calls status 23 means retry with more space. Status 34 on
a path leaves the count of the accepted prefix available.

## Scaffolding and remaining work

Under oracle/ the harness has 2,465 text lines and the adapter has
526 more, counted recursively with wc -l. Counts exclude compressed
vectors. The adapter also uses the tape conversion
and status constants from the harness. Generated bindings, scratch copies,
and generated test functions are outside these counts. None contributes
to port coverage. The K tests for runtime bounds predate the change to
harvested replay. The corpus includes graph isolation and retirement
checks, synthesized wire failures and stock lowerer inputs. The original
argument and folding suites still need a plan producer and engine.
The host oracle and the full lowering suite are not marked replayed.


## Reproducing the comparison

The full check harvests the pinned Rust outputs and compares them byte
for byte with the decompressed oracle/vectors.tsv.gz before replay.
The join rejects duplicate declarations. The test and library Wasm
links reserve a 1 MiB stack. Run `./check.sh build` for library builds
without the reference checkout.

For each line of oracle/kmutate.tsv, run the following from this
directory with FILE and FAMILIES set to its first two fields. The
runner unpacks the committed vectors, joins the local copy, selects
the listed replay families and checks their private cases.
Set MAX to 12. The shape and transform families include capacity tests. See mutation-survivors.tsv for equivalent
changes.
The table records the sampler separately from the named faults
in evidence.json. The runtime_bounds module itself contains tests.

```sh
kmutate "$FILE" --root . --max "$MAX" --run "python3 oracle/mutate.py $FAMILIES"
```
