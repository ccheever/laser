# An independent box filter on a frozen compiler

[LLP 0048.002](../../../llp/0048.002-frozen-machine-author.research.md)
records the design, reviews, results and limitations. The author
had the problem, existing K material and a fixed executable.
A separate experimenter supplied the controls. No new lowering,
instruction definitions or verifier rules were used.

## Replay

Use Darwin Arm64. The recorded run used macOS 27.2.1, SDK 27.2,
Apple M5 Ultra, Homebrew Clang 22.1.8, Rust 1.100.1, Apple's
Python 3.9 and Lean 4.36.0. Run here in a checkout with the
history for `a1571d3b`. Use a new work directory. Git archives,
build products and trial binaries stay there.

```sh
work=$(mktemp -d)
python3 -B run.py "$work/trial"
python3 -B probes.py "$work/trial"
```

`run.py` builds the pinned archive offline and compares the K
source, graph, credit proof and direct leaf digests with
[frozen.json](frozen.json) from the independent author. Each
successful exact run requires Pilot, guarded, exact and direct
caller agreement. The design does not prove all arithmetic.
`probes.py` reproduces the negative results. None of these
private leaves can be selected by a production build.

For the published intervals alone, run `python3 results.py pairs.csv`.
The optional timings need a local copy of
[libyuv](https://chromium.googlesource.com/libyuv/libyuv/+/bf53e344621b84b0f1fa9245a59e1ab4b641bf3a/source/scale_neon64.cc).
Only the three pinned translation units are built. The script
reads that Git revision regardless of the working tree.

```sh
git clone https://chromium.googlesource.com/libyuv/libyuv.git "$work/libyuv"
python3 -B measure.py "$work/trial" "$work/libyuv"
python3 results.py "$work/compact.csv" "$work/trial/pairs.csv"
otool -tvV "$work/trial/sixteen/first0/bench" > "$work/disassembly.txt"
```

## What executes

The executable reference [candidate.lsrk](candidate.lsrk) reads
two 2N-byte slices and edits an exclusive N-byte slice. Invalid
shapes leave it unchanged and return zero. A zero-length valid
row returns one. [helper.lsrk](helper.lsrk) isolates what happens
to the portable proof on extraction.

The machine inputs are x0 and x1 for the two read pointers,
x2 for the destination and w3 for N. The result is w0.
All loads use little-endian order. Group counts come from the
caller. The private loop trusts the exact valid shape, count
and disjoint output. Only use these listings with the matching
checked caller or the prevalidated research fixtures.

| Listing | w4 | Main loop | Body words |
|---|---|---|---:|
| [scalar](scalar.lsrm) | unused | 12 instructions per output | 16 |
| [packed](packed.lsrm) | N/4 | 32 per four, byte stores | 56 |
| [word](word.lsrm) | N/4 | 34 per four, word store | 58 |
| [sixteen](sixteen.lsrm) | N/16 | 122 per sixteen, byte stores | 146 |

Division truncates. Packed sums occupy separate 16-bit fields
within W registers. All listings have a scalar tail or are
scalar throughout. The wide unroll finishes with the first
group so its load and store can advance the base pointers.
The checked bodies are extracted unchanged via the frozen
compiler's private trial API. Before calling, the harness
compares the symbol, extent and contents with the expected
words. A separate build replaces the first instruction to
exercise that check. The experiment measures what these leaves
could do on prevalidated data. It skips the real trial admission
path during timing.

## Data and controls

`pairs.csv` has six pairs of batch nanoseconds per row. Divide
by `reps` for ns per call. `first` is 1 when the left arm ran
first in round zero. Order alternates over six rounds. Each
process checks outputs and canaries before timing. Five builds
per link order, four processes per build. The rebuilt executables
also store addresses in `addresses.json`. The linker moves the
private K procedure before and after the expert procedure.
Rust functions move with padding but remain ahead of both.

| arm | Left | Right |
|---|---|---|
| libyuv | machine K | libyuv NEON, Any wrapper for 961 |
| rust | machine K | separately compiled safe Rust |
| intrinsics | machine K | Rust NEON using explicit vector accesses |
| repeat | machine K | identical call |
| portable | exported portable K | libyuv as above |
| portable_rust | exported portable K | safe Rust |
| checked_rust | Rust shape checks and quotient, then machine K | safe Rust |

Safe Rust checks lengths and uses chunks. The intrinsic code
uses explicit vector loads and stores over full arrays. The
portable call includes generated bindings, shape validation
and status handling. Each timed arm repeatedly processes the
same hot row. Two adjacent source rows and one output use
5N requested bytes, up to 9,600 total. No conversion, staging
allocation or frame traversal is included. Peak process memory,
padded row pitches, cold data, energy and application performance
were not measured. There is no shipping Rust baseline for this
new task.

## Typed vector follow-up

[LLP 0048.003](../../../llp/0048.003-typed-vector-operations.rfc.md)
retests the author's proposed `pairwise.lsrm` unchanged, including
its comment about the earlier frozen compiler. `split.lsrm` is a
second schedule using LD2 and widening across halves. Both require
a compiler with the new operations. To reproduce from this directory
use a fresh destination and a checkout containing the libyuv revision
above. An optional third argument pins the Laser commit, default HEAD.

```sh
python3 -B results.py vectors.csv
python3 -B vectors.py "$work/lanes" "$work/libyuv"
python3 -B results.py "$work/lanes/vectors.csv"
```

`vector-words.json` pins source, listing and direct code identities.
Proofs are rebuilt and checked for the requested compiler revision.
`vectors.csv` retains 26,400 pairs with the same encoding as above.
Four more comparisons use the following arms.

| arm | Left | Right |
|---|---|---|
| checked_neon | Rust shape checks, then machine K | Rust NEON |
| checked_libyuv | Rust shape checks, then machine K | libyuv |
| bare_checked | machine K | Rust shape checks, then machine K |
| portable_neon | exported portable K | Rust NEON |

The timed Rust wrapper receives valid borrows. Private trial
admission runs separately. Rust checks equal lengths
and the input to output ratio. The K wrapper also checks a count
limit. libyuv takes a stride and assumes valid input sizes. None
of the timings include selecting a production implementation.
