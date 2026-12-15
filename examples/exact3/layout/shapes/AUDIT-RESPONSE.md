# Response to the layout/shapes audit

The ledger counts 595 source lines and 175 replayed test lines.
[Evidence](evidence.json) records the host, pins, commands and results.
The independent reviewer kept polygon.rs at complete, rung 3.

## Round 3

### 1. Active edge at the midpoint (NEW-M4)

[Three Rust vectors](oracle/horizontal.jsonl) place the horizontal
even-odd polygon with x coordinates 100, 300 and 200 at y = 49, 50
and 51 in band [0, 100]. Rust returns the full gap [(0, 1000)] on
each input. I changed the upper edge test in sh_order from `<=` to
`<` in scratch. Wasm replay failed at y = 50 with zero gaps instead
of one. Unchanged K passed all three. The [harvest](oracle/harvest.sh)
compares the saved answers with fresh Rust output before replay.

### 2. Crossing at the upper endpoint (NEW-M2)

[test_sh_crossing_upper_endpoint](exclusions.lsrk) varies the second
edge's starting x through 8, 9 and 10. Its line meets x = 5 at
y = 3.75, 5 and 6.25. Only 3.75 is inside the edge. At and above
5 the helper returns the first edge's starting y, zero. This checks
the crossing before a duplicate can consume scratch and disappear
during deduplication. Changing `>=` to `>` failed this test on Wasm.
The previous lower-endpoint case remains in place.

[The regression suite](oracle/mutations.py) now requires both edits
to build with Lean and fail replay. Neither finding needed a change
to the geometry implementation.

### Integration controls

[The bypass check](oracle/adapter/bypass.py) makes one early return
at a time in the disposable adapter. It substitutes Clear for Both,
an empty gap vector or a missing edge. Each edit must fail an original
Rust assertion. The edits failed five, seven and three tests respectively
on macOS. A compiler error cannot satisfy this check. The gate
also requires evidence of calls to all three K entries. The adapter
passes typed geometry and raw alpha samples. There is no serde
conversion, text parser or encoded image format in this crate.
The two queries retain the refusal, retry and limit checks described
below. [Evidence](evidence.json) records the observed counts.

## Round 2

### 1, 4, 10 and 11. Polygon reach and the numerical oracle

I recorded [eight libm answers](oracle/polygons.jsonl) in commit
`3cee2165e` before editing K. On individual replay the old portable
Wasm failed cases 2, 3, 4, 7 and 8. The old Darwin Wasm failed cases
1, 3, 4, 5 and 6. Cases 7 and 8 are the two whole-pixel triangles.
Both old definitions and the host selector are gone. [polygon.lsrk](polygon.lsrk)
calls the shared base_hypot on raw binary64 words. [geometry.lsrk](geometry.lsrk)
uses base_sqrt from the same [vendored file](vendor/base/libm/roots.lsrk).
No host selection remains.

[reference.py](oracle/reference.py) keeps an untouched crate and changes
only the two math calls in the numerical oracle's Rust source. The
[harvest](oracle/harvest.sh) compares all eight saved answers on every
host. The full K differential uses libm 0.2.16. The Rust platform
comparison runs separately on the same inputs. See [research.md](research.md)
for macOS measurements and the independent Linux figures, including the
distinction between the reviewer's 24 and 568 different bands.

### 9. Cargo artifact layout

The old script failed on Linux with E0463 for exact_layout_shapes.
[The linker driver](oracle/link.py) uses filenames from Cargo JSON for
every direct and transitive dependency. The clean run used Cargo and
rustc 1.100.1 with no prepared dependency directory, symlinks or edits
to the Rust tree. Cargo runs offline and locked.

### 12 and 13. Evidence and host differences

The [math comparison](oracle/hypot_check.rs) calls the host, the libm
crate and K at run time on every host. No reconstructed answer stream
remains. NaNs are compared by class and all other results by bits.
[evidence.py](oracle/evidence.py) records the active environment pin,
binary SHA-256, actual compiler versions, host, Lean reports, platform
differences and per-suite counts. The pin has no fallback literal.
The dependency tests are host-dependent. The evidence retains their
actual ignore and call counts, including zero next-edge calls in block.
The separate shapes suite exercises both queries.

### 14. Clean clone

I ran the full check unedited from outside a fresh local clone with
new target and compiler cache directories. I unset RUST_TREE to test
the EXACT3_BASE fallback using the disposable pinned Rust tree. The
repository check runs in a clone. A source archive without a Git index
records the npm gate as skipped. The K-only mode needs no Rust tree.

### 15. Slab midpoint order

The NE mutation changes the order of addition. The private midpoint
test takes −1 and the next representable value above 1. The required
order rounds their difference to 2 and yields positive zero. Adding
the bounds first yields 2^-53. Both the test and the seeded NE mutation
are part of the gate. A repeated-key slab test also checks that a
zero-height slab produces no span.

### Mutation sweep

I ran kmutate with default seed 1, 40 edits per file and two workers,
using the crate directory as root. The initial run covered the seven
shape implementations at `bcbd7b6e6`. I also checked both unchanged
vendor files with the later private tests. [sweep.tsv](oracle/sweep.tsv)
records the original file, line, edit and disposition. Lines refer to
the swept source before the guard extractions.

| Scope | Seeded | Initially refused | Added tests | Equivalent in shapes |
|---|---:|---:|---:|---:|
| Seven shape implementations | 280 | 226 | 28 | 26 |
| Shared roots | 40 | 9 | 1 | 30 |
| Layout unit | 40 | 1 | 0 | 39 |
| Total | 360 | 236 | 29 | 95 |

No sweep timed out. Each equivalent edit has a
[reason](mutation-survivors.tsv). Some affect functionality unused by
shapes, particularly binary32 roots and layout-unit conversions.
This makes no claim about equivalence for callers of those other APIs.
[recheck.py](oracle/recheck.py) verifies the changed predicates against
the private tests and 836 committed rows including Round 3. Its 30 assertions cover 29
original survivors. The two partial-row edits now share a helper and
both positions of two ambiguous comparison edits are exercised.

To repeat with TMPDIR set to an existing scratch directory and the
compiler environment configured, run these commands in this crate.

```bash
for f in polygon geometry edge lib mask model spans vendor/base/libm/roots vendor/unit/lib; do
    kmutate "$f.lsrk" --root . --run 'bash oracle/mutant.sh' --jobs 2 --timeout 90
done
d="$TMPDIR"
. oracle/join.sh
python3 oracle/recheck.py
```

The improved tests check the two bounds of a crossing, each endpoint
of the band, zero masks, partial rows, threshold equality, reservation
status at u32 maximum, a row product that would wrap, and the early
return before any retry on an empty band. The separate regression
suite now has 76 edits in [check.sh](check.sh).

## Round 1 retained checks

## 2. Test status and counts

[Coverage](coverage.csv) now uses newline counts of 177, 266, 152 and
175. The test row is `replayed`. [evidence.py](oracle/evidence.py)
checks both conventions. I removed seven duplicate K tests. The seven
original Rust functions still supply 32 intercepted calls, checked
byte for byte against [fixtures](oracle/fixtures.jsonl). The current
standalone tests cover private choices, refusal, retry and
numeric primitives.

## 3. Clip boundary

[compare.rs](oracle/compare.rs) places the four outside or touching
insets from E53, E55 and E57 in a 640-unit container with Start, End
and Clear. Each must leave the entire interval free. B1 now fails.
B2 and S1 also run in the mutation suite.

## 5. Refusals

`test_sh_malformed_rows` in [exclusions.lsrk](exclusions.lsrk) calls
both queries on short rows, invalid kind and flow, invalid parity,
thresholds −1 and 256, and invalid coordinate or byte ranges.
F1, F2, both halves of F3 and the separate next-edge frame mutation
all fail. Direct tests also check short storage and u32 limits.

## 6. Equal crossings

`test_sh_order_and_workspace` observes the two equal midpoint indices
of a bow tie. T1 fails if the second is inserted first. The differential
also exercises repeated edges and both fills. K preserves input order.
Rust's unstable sort makes no such promise, so equality on every
possible large coincident group remains unproved.

## 7. Capacity

[Node replay](oracle/replay.mjs) starts from zero, checks both guard
words after every call, requires progress and retries with the larger
of double capacity and the requested size. This applies to every
mutant. The private test forces vertex and crossing collisions
separately, an exact span collision and the two-word reservation.
Both P1 edits, R1 and N1 fail. The evidence check compares retry counts
across native and Wasm in each mode.

## 8. Other observations and portability

- A1 and G1 exercise the private arc tie and mask stopping predicates.
  L2 shortens the fallback bisection, which now has a direct test.
  E1 fails on a margin-free ellipse with radii 1,799,999,999 and
  30,000 at distance one. The exact chord rounds outward to the full
  horizontal radius. Floating evaluation alone loses one unit.
- C2, W1 and K1 check saturation, checked determinant overflow and the
  mask row sign. Min and max now return the numeric operand with a NaN
  on either side. The private test checks both argument orders.
- [check.sh](check.sh) uses environment tools and trees with output
  beneath the configured build directories. It requires Bash and
  wasm-ld on PATH. An archive of only this crate passed `check.sh k`
  with no Rust tree configured. The full rerun used fresh caches,
  no lane variables and a different working directory.
