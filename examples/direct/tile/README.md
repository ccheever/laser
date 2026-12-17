# Batched 4×4 transpose

An independent author experiment on a frozen Darwin arm64 compiler.
The author used the supplied K samples, region listings and draft LLPs.
Workload and sizes were chosen before implementation. The author received
no reference implementation or benchmark measurements.

For the later compiler and measurements, see [the structure transfer
follow-up](../tuples/README.md). The rejection control below and
the filename `unsupported.lsrm` belong to this original freeze.

## Contract and choices

Each 16-word matrix is contiguous. Convert row-major u32 input to
column-major output, keeping the tiles in batch order. This also converts
four contiguous records of four fields each to groups of like fields.

* In [tile.lsrk](tile.lsrk), `transpose` takes initialized, disjoint u32
  slices and edits only the destination. Equal lengths divisible by 16
  return 1, including zero. Other shapes return 0 and leave output intact.
  The native export `laser_transpose` takes two slices and an out pointer.
  Its C status must be zero before consuming the u32 result.
* The private leaf `transpose_tiles` takes x0 and x1 as source and
  destination addresses. w2 is the number of **tiles**, with unspecified
  high bits in x2. w0 returns 1. Call only after checking the shape and
  disjoint views. The leaf owns no heap storage or stack frame. It touches
  64 input bytes and writes 64 output bytes per tile, using x0–x2, v0–v7
  and flags. The guarded host and replay harness have separate costs.
* Primary sizes are 1, 8, 63, 256 and 4,096 tiles, at 64-byte alignment and
  one word past alignment for both views. The last case has two 256 KiB
  buffers. Time the leaf and the checked call separately.

## Schedules

[packed.lsrm](packed.lsrm) is the primary schedule, selected before seeing
timings. The two loads use the same incoming address. Load rows 2 and 3
at offset 32 first, then rows 0 and 1 with a 64-byte post-increment. The
nested `pair_rows` operations ZIP rows into 64-bit half-columns.
With the input numbered 0 to 15, v4 holds 0,4,1,5 and v5 holds 8,12,9,13.
An ST2 on 64-bit lanes writes 0,4,8,12,1,5,9,13. The next pair writes
the remaining columns. This replaces four explicit shuffles from the
first schedule with interleaving at the stores. Whether that pays for
two dependent store address updates is a measurement question.

[tile.lsrm](tile.lsrm) is the initial schedule. It transposes adjacent
rows by even and odd columns at two separately assigned sites, then
uses two nested ZIP operations to join halves before ordinary paired
stores. [flat.lsrm](flat.lsrm) hand-expands the primary for comparison.

## Reproduce

From a scratch copy of this directory, set LASER to the frozen executable.
The original binary SHA-256 is
`e063a14899ec00ec36dfaccb63ac522f2f8f698ca38196aea1660c86587d3f16`.
The original run used Python 3.9.6 and Apple clang 21.0.0.

```sh
set -eu
LASER=${LASER:-../laser}
export TMPDIR="$(mktemp -d "$PWD/tmp.XXXXXX")"
export LASER_CACHE_DIR="$TMPDIR/cache"
mkdir "$LASER_CACHE_DIR"
python3 oracle.py > inputs
for graph in packed flat tile; do
  "$LASER" test-region tile.lsrk "$graph.lsrm" --replay inputs \
    --exact-body --caller transpose --json > "$graph.json"
done
python3 reject.py "$LASER" > rejects.json
"$LASER" build tile.lsrk --release --emit-abi "$TMPDIR/abi" \
  --static-lib "$TMPDIR/abi/libtile.a" --json
clang -dynamiclib -Wl,-force_load,"$TMPDIR/abi/libtile.a" -o "$TMPDIR/libtile.dylib"
python3 -B portable.py "$TMPDIR/libtile.dylib" > portable.json
```

## Observations and limits

[oracle.py](oracle.py) independently zips matrix rows, checks involution
and generates 73 cases. The replay file SHA-256 is
`e317cbc88dae3629bca4d9d971335b0e20c47135c6856e41acdc32274188de48`.
It covers all 16 single-marker placements, the empty input, tagged and
extreme words, seeded primary and nearby sizes, all possible partial tile
lengths with and without a leading complete tile, and unequal slices.

All 73 cases passed the guarded, exact and direct runs on each accepted
listing. 36 reached the leaf and 37 bypassed it. The native portable
call passed 146 checks including canaries and source preservation in both
placements. The portable build retained an index check for the transposed
source address. This evidence covers sampled equivalence. The trials
remain test-only and carry no general result proof or production selection.

| Listing | Direct words | Executed steps | Peak steps | Static bound |
| --- | ---: | ---: | ---: | ---: |
| packed | 14 | 51,704 | 40,964 | 49,156 |
| flat | 14 | 51,704 | 40,964 | 49,156 |
| tile | 18 | 72,328 | 57,348 | 65,540 |

Packed and flat yielded identical guarded, exact and direct code hashes.
The direct BLAKE3 was
`93dff48ea917502a2b11b8e00881dd8012da827aadf86d0a0d6d3e3d2f68bb0e`.
Their proof hashes differ because packed also checks the register program.

[reject.py](reject.py) checks the first erroneous lane, an outer input
overlapping an output, a nested duplicate writable argument and one
legal but wrong edit to a shared ZIP definition. The legal edit failed on
the numbered tile at output word 0. The other three failed parsing.
The alias diagnostics name the formal and offending call. The map
diagnostic identifies the exact lane and expected index.

The two schedules passed on first trial. Finding the required base words
needed the frozen routing source. Manually matching ZIP operand order,
map indices and words duplicates work. A way to inspect legal spellings
and base words by shape would help. The desired single-instruction LD4
in [unsupported.lsrm](unsupported.lsrm) assembled with clang but failed
the frozen K parser. It would require four memory results. The two-input
register map cannot express this load by itself. No timing claim follows
from its shorter listing.
