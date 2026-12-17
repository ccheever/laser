# Arm64 structure transfers in private K trials

The [original tile](../tile/unsupported.lsrm) was rejected on its author's
frozen compiler. Keep that listing and the historical rejection intact.
The first series here runs the same source on the revised compiler.
The [pixel example](opaque.lsrk) exercises a different representation.
Both new pixel schedules and the store-order follow-up are by the
compiler developer. They do not count as another independent author.

## Replay

On Darwin arm64 with Lean 4.36, Rust 1.100.1, Clang and LLVM MC 22.1.8
on PATH, run from the repository root. Supply a local libyuv checkout
with revision `bf53e344621b84b0f1fa9245a59e1ab4b641bf3a`. Use a matching
revision of this directory and the compiler. The scripts build an
offline archive of the requested compiler revision, link and time the
trials. The recorded runs reused the identical frozen binary for the
second series. The examples and drivers live in the calling checkout.

```sh
t=$(mktemp -d)
d=examples/direct/tuples
python3 -B examples/direct/programs/routes.py --tuples | cmp - crates/laser-pilot/src/region/tests/tuples.txt
(cd lean/LaserCheck && lake build LaserCheck.RegionBlockTests && lake env lean ../../"$d"/Layout.lean)
python3 -B "$d/measure.py" "$t/initial" "$LIBYUV" HEAD
python3 -B "$d/measure.py" "$t/next" "$LIBYUV" HEAD --forward
python3 -B "$d/evidence.py" "$t/initial" "$t/next" | cmp - "$d/linked.json"
for table in tile opaque forward
do
  python3 -B examples/direct/box/results.py "$d/$table.csv" > "$t/$table-summary.csv"
done
```

[The evidence](linked.json) lists the source, case, certificate and
body digests and every direct word in instruction order. Rebuild it
using [evidence.py](evidence.py). The digest of generated C or Lean
can change when its generator changes. A mismatch requires inspection.
Inspect the linked loops with `otool -tvV "$t/initial/opaque/first0/bench"`.
For a shorter trial, use `laser test-region` with the [oracle](oracle.py)
and the checked caller. The compiled entry requires disjoint initialized
views and u32 element counts.

```sh
python3 -B "$d/oracle.py" > "$t/pixels"
target/release/laser test-region "$d/opaque.lsrk" "$d/opaque.lsrm" \
  --replay "$t/pixels" --exact-body --caller opaque --json
```

## Contract and evidence

[opaque.lsrk](opaque.lsrk) copies a three-byte pixel in memory order
and appends 255. This is the byte convention of libyuv's
`RGB24ToARGBRow_NEON`. The public K function returns zero without editing
for mismatched lengths, otherwise one. The internal loop takes x0 and
x1 as source and destination addresses, w2 as output bytes divided by
64 and w3 as output bytes divided by four. The counts are zero extended.
The last four bits of the pixel count give the scalar tail. The 170
cases include zero, each tail, single-channel impulses, boundary values
and 68 shape errors. Both [schedules](opaque.lsrm) [agree](group.lsrm)
with the independent oracle. The transpose retains its [contract and
cases](../tile/README.md). All schedules passed its 73 cases, with 37
early refusals. Test-only direct calls were checked at their call sites.

The [Lean map](Layout.lean) proves inverse and coverage for both orders
of the two dimensions with arbitrary positive lane sizes. Separate checks
pin representative word decodes. [The table](../../../crates/laser-pilot/src/region/tests/tuples.txt)
gives 212 words from LLVM MC and independently computed output bytes,
including zeroed high halves on D loads. Pilot and hardware each run that
table. The byte-map lemma does not establish the complete Arm semantics
or equality to either portable K function. The portable release exports
retained checks. Lean approved 5 of 16 CheckIr sites for the pixel
function and 1 of 3 for transpose.

A tile uses 64 bytes per view. The 4,096-tile pair occupies 524,288 bytes.
A pixel needs three input and four output bytes. At 1,920 pixels the
views occupy 13,440 bytes. The measured K machine loops use no stack
frame, heap, format conversion buffers or spill slots. Tile bodies have
8 to 14 words. The pixel bodies have 23. The linked Rust NEON pixel
control has a 16-byte frame entry. At 961 pixels libyuv's Any wrapper
uses two 256-byte temporary arrays in source and copies the remainder.
That comparison includes the tail policy. The other measured widths
use the handwritten loop directly. These sizes exclude the harness
and make no claim about process memory or an integrated subsystem.

## Reading the measurements

[measure.py](measure.py) links the emitted code with the Rust
[driver](bench.rs). The latter checks entry address, extent and every
instruction against the expected replay before timing. Inputs start
at a 64-byte boundary or one element beyond it, meaning four bytes for
tiles and one for pixels. Each timed condition first checks all arms
against a separate byte or index oracle. The harness checks status,
output, canaries and symbol order. It warms and reuses the same buffers.

| Paired file | Primary | Second | Third |
|---|---|---|---|
| [tile](tile.csv) | [LD4, high pair first](../tile/unsupported.lsrm) | [LD4, ST1](../tile/linear.lsrm) | [ZIP, ST2](../tile/packed.lsrm) |
| [opaque](opaque.csv) | [SUBS before ST4](opaque.lsrm) | [SUBS after ST4](group.lsrm) | libyuv NEON, Any for 961 |
| [forward](forward.csv) | [low first, single advance](../tile/forward.lsrm) | [two advances](../tile/split.lsrm) | original high first |

The forward series is exploratory. We tried it after seeing the offset
penalty and inspecting the order of the two stores in linked Rust.
It keeps the original listing as a within-run control. No changes to
the compiler occurred between series.

| Arm | Left | Right |
|---|---|---|
| safe | Checked primary | Inlinable ordinary safe Rust |
| neon | Checked primary | Checked Rust intrinsics, single group |
| double | Checked primary | Checked Rust intrinsics, two groups |
| inline | Checked primary | Inlinable Rust intrinsics, two groups |
| second | Checked primary | Checked second |
| third | Checked primary | Checked third |
| bare | Direct primary | Direct third |
| boundary | Direct primary | Checked primary |
| portable | Portable K export through its Rust binding | Inlinable safe Rust |
| repeat | Checked primary | Same checked primary |
| other | Checked second | Checked Rust intrinsics, single group |

“Checked” here means the same Rust slice shape and length checks.
Disjointness comes from Rust borrows. K code runs as the extracted
private body. Timing excludes full trial admission, verification and
production selection. The Rust controls use `rustc -O -Ctarget-cpu=native`
in the driver crate. The pinned libyuv sources use `clang++ -O3 -mcpu=native`.
The primary and alternatives share a binary. Each of two symbol orders
uses five padded links, four processes per link and six alternating
pairs per process. Raw values are batch nanoseconds. Divide by `reps`
to recover per-call time. The ratio is left over right. The summary
uses the median of process medians of pairwise ratios. Medians of
individual times need not give the same ratio. Pointwise 95% intervals
resample links and processes 5,000 times. Treat small differences with
care, particularly where identical calls drift. See
[the decisions](../../../llp/0048.006-structured-transfers.rfc.md#assessment).

## Single-group control

The [tile](tile-single.csv), [forward](forward-single.csv) and
[pixel](opaque-single.csv) follow-up files use `--single` on each
of the two `measure.py` commands above. This replaces the arm list
with single, inline, neon, repeat, third and second and adds a pixel
count of 975 to timing. The single arm pairs the checked primary
with inline one-group Rust intrinsics. The benchmark starts with
valid slices and checks their shape before repetition. Inlining lets
Rust take advantage of those facts. This comparison exposes costs
an integrated caller can avoid. It does not isolate call latency.

The first series used compiler source at `5c101c5217871e3232f1862dfcac06e80c0a940d`.
The update made flag preservation explicit in the Lean checker.
[linked.json](linked.json) records that revision's proof digests.
The instructions and all other recorded fields are unchanged.
[Linked Rust excerpts](rust-loops.txt) show the NEON control and
the inline sites from the first padded link, primary ordered first,
in the single-group follow-up. Recheck `otool -tvV` on your build.
The excerpts include loop instructions, omit setup and cleanup and
do not characterize the complete cost of an arm.
