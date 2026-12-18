# Incremental line fitting and hit testing, Rust controls

Both entries are final. I had no prior exposure to this exercise. I worked
from the supplied brief on a Darwin arm64 M5 Ultra for about twelve minutes.

Run in this directory with Rust 1.97.0 and Homebrew LLVM 22.

```sh
./build.sh
./test.sh
./bench.sh > repeat.csv
python3 summary.py < timing.csv
```

Each script rebuilds the same object. See `build.sh` for the compilation
command. Two builds reproduced the SHA-256 in `checks.log`. The object
exports the four requested symbols and has no undefined symbols.

## Implementation

One u32 per glyph holds its inclusive cumulative sum. Any prefix is a valid
line. Extension reads the old width once and considers at most 24 advances
per block. A widened sum including the old width must fit the limit before
any store. Nonnegative advances make that test sufficient for every prefix.
Smaller blocks and then a scalar scan resolve the first rejection, zeros
included. Even 25 maximal u32 terms fit u64.

* Rain uses safe Rust after the ABI converts disjoint storage into slices.
  Sixteen scalar words share partial sums between validation and output.
* Gale mixes sixteen NEON words and eight scalar words so their sums can
  execute independently. Vector accesses stay inside checked 24-word blocks.
* Both hits halve the interval until three eight-word windows cover it.
  The last qualifying window start determines which ends to count. Under
  eight words they use a smaller search. Gale unrolls two halvings and uses
  unchecked indices and NEON. See the bounds arguments in `rust.rs`.
  Worst-case search is logarithmic, including all ties.

The ABI trusts initialized, aligned, disjoint ranges with exclusive edit
access and writable output. Zero lengths allow null. The line prefix must
be valid. Darwin arm64 supplies NEON. The object uses no heap or auxiliary
persistent state. Largest stack frames were 48 bytes for rain_fit, 16 for
gale_fit and zero for either hit. Text was 2,048 bytes, the object 2,752
bytes. One rebuild took 0.09 s wall time.

## Evidence and limits

`test.c` ran 1,222,780 API checks per control with a scalar u64 model,
complete storage comparisons, invalid shapes, null empty buffers, maximum
capacity, ties, overflow, random undo and extension, protected boundaries,
read-only inputs and queries. These tests sample the possible sequences.

`timing.csv` contains local tuning measurements. One warm-up pair precedes
20 alternating-order pairs per case. Each batch cycles over 128 prepared
runs, including word offsets, zeros and ties. Splits alternate around one
third. The second run fits all, stops two words short or accepts one word.
The mixed case cycles through those three. The timer includes ABI calls,
validation, line construction and checksum, with input generation outside.
Fit measures two fits. Integrated adds one hit after each and six more.

| Total words | Mixed integrated Rain / Gale (ns) | Mixed fit Rain / Gale (ns) |
| --- | --- | --- |
| 17 | 14.74 / 15.26 | 5.96 / 5.19 |
| 257 | 43.10 / 36.08 | 23.33 / 19.78 |
| 4096 | 365.93 / 307.22 | 323.82 / 268.25 |

These are medians. The summary also reports paired ratios and empirical
percentiles. The host was noisy. At 4096 the Rain/Rain integrated 10th–90th
percentile ratio ran from 0.947 to 1.338. Gale lost the shortest mixed
integrated median. This local harness supports no adoption claim.

Discarded trials included per-word branching, several unroll widths, pure
NEON, interleaved vector loads and stores, automatic vectorization, plain
partition search and multiway probes. The simple scalar scan lagged on long
runs, and the vector-only layouts lost to mixed arithmetic. Wider search
unrolling hurt short runs. One initial shrinking-slice version failed borrow
checking. The final loop borrows the block temporarily before advancing.
