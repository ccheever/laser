# Handwritten line layout control

My sole entry is `asm.o`, built from `asm.S` on Darwin arm64, Apple M5 Ultra, Homebrew Clang 22.1.8. I had no prior exposure to this particular problem. I used the supplied brief and authored the operations directly in assembly. The C program checks and measures them separately.

```sh
export PATH=/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH
clang -c asm.S -o replay.o
cmp asm.o replay.o
clang -Wall -Wextra -O3 -mcpu=native test.c asm.o -o test
./test check
./test > new-timing.txt 2> new-raw.txt
```

`./verify.sh check` builds a temporary executable and checks byte-identical assembly. Omit `check` to run the benchmarks too. The saved original output is in `timing.txt` and `raw.txt`. The submitted object has SHA-256 `49e0ddb959947eb96b0b1d22642d29a61ef3ea70d24c4293ab90efd4781ff8ea`.

## Invariants and costs

Every committed word holds the cumulative end width. A rollback simply selects a shorter prefix. Fit loads only the last old word when used is nonzero. It bounds inspection by both the available input and the remaining capacity. It can look ahead up to 23 extra initialized advances within a rejected block. The main loop combines two groups of eight NEON words and four scalar words each. Exact unsigned 64-bit sums test the old width plus 24 advances before any narrow prefix arithmetic or store. Every intermediate width is bounded by that total. A failed block is retried in fours and then individually. The same strict greater-than stop accepts zeros at the limit. Work is linear in the number inspected plus constant overhead.

For eight or more words, hit first selects an overlapping power-of-two window. With n words and P the largest power of two at most n, a successful comparison at n-P permits skipping n-P words. A failed comparison puts the answer at or before n-P, which is less than P. Every subsequent step selects a half by its left half's last end. There are at most 17 four-instruction steps. The entry address follows from validated n. The final eight words contribute the negative count strictly greater than x to the end index, preserving all ties. The shorter cases use bounded scalar or overlapping vector loads. Worst case is logarithmic.

Both leaf functions use zero stack bytes, zero heap, zero persistent bytes beyond the caller's committed words, and no external symbols. `llvm-size -m` gives 1,052 bytes of text including alignment. The object occupies 1,448 bytes. The mask is made from immediates. The code assumes the brief's disjoint initialized ranges, word alignment and Darwin little-endian arm64 ABI, including ordinary unaligned vector accesses. There is no dependence on the test harness or any line preprocessing.

## Checks and experiments

The checked run includes 40,000 randomized extensions with prefix rollback, comparisons to scalar 64-bit arithmetic and linear hit counts, sentinel byte checks, exact UINT32_MAX totals and overflow at every position through 96, all power-of-two neighborhoods through maximum capacity, invalid shapes, null empty buffers and tie-heavy prefixes. Guard pages bound both buffers in short cases. Read-only mappings separately protect input, old committed words, a line on which the first advance fails and query storage. Every generated timing fixture is also checked before measurement.

I discarded a simple eight-word scalar tree, fully vectorized shift-and-add and table variants, and a transposed LD4/ST4 scan. They trailed mixed scalar and vector code on long runs. A predecrement experiment initially lost eight words from the retry count on a rejected group. The randomized checker exposed this, and the final retry path explicitly replays the rejected block. I tried several group sizes and carry orders. Two 12-word groups shared the exact check well. I retained validation before narrow calculations even where speculation timed similarly. A looped binary search and fully scalar unrolled search trailed a vector finish. Four and sixteen final lanes gave less balanced results across the primary lengths. These were local development comparisons only.

## Measurements

The table gives my local median nanoseconds with the fourth and twelfth sorted batch means in parentheses, out of 15. These spreads describe repeatability, with no inference of superiority to another implementation.

| Glyphs | Second run | Two fits and eight hits | Two fits alone |
| ---: | --- | ---: | ---: |
| 17 | Full | 11.87 (11.86–12.38) | 4.58 (4.53–4.66) |
| 17 | Late | 11.71 (11.69–11.86) | 4.69 (4.65–5.54) |
| 17 | Early | 11.85 (11.41–12.07) | 3.98 (3.91–4.00) |
| 257 | Full | 42.51 (41.09–42.68) | 28.26 (27.94–28.38) |
| 257 | Late | 38.88 (38.80–40.19) | 27.69 (27.58–27.97) |
| 257 | Early | 27.75 (27.70–28.04) | 13.19 (12.91–13.64) |
| 4096 | Full | 354.62 (352.68–358.69) | 327.81 (322.34–330.80) |
| 4096 | Late | 332.36 (328.20–336.48) | 302.09 (300.74–311.21) |
| 4096 | Early | 142.18 (139.77–144.24) | 117.68 (116.70–125.53) |

Raw rows give length, stop mode (0 full, 1 late, 2 early), group (0 integrated, 1 fits, 2 diagnostic hits), repetitions per batch and fifteen elapsed nanosecond values. Each group warms up for 1,024 repetitions. The diagnostic hits use a separate linear fixture. Samples use CLOCK_UPTIME_RAW and request interactive QoS. The benchmark cycles 256 presynthesized inputs with varying offsets, about one fifth zeros, limits, mixed ties and other positions. It charges both calls from empty, validation, all layout work, outputs and harness overhead. The integrated group issues one hit after the first fit and seven after the second. Fixture generation and correctness checking are outside timing. The first split is floor(n/3) or one more. Late stops leave floor(n/10)+1 unused. Early stops accept zero to three additional words. Shared machine load, cache state and a different input distribution can affect other runs. I did not observe other submissions.
