# Stereo width control on a frozen K compiler

[observed] I chose this workload, storage, arithmetic, test inputs and schedules
independently. I read the frozen region documentation, implementation and
examples. I had no competitor source, timing data or compiler changes. The
frozen executable used here had SHA-256
`56c3d3a68bc9ead1a1871fd39b1320a102cee7a365b0c5751325f9a07b80283c`.
See LLP 0048.003#revision
for the intended scope of the private machine trial.

## Contract and storage

One u32 holds two signed PCM16 samples, left in the low half, right in
the high half. The little-endian Apple Arm64 leaf sees interleaved L,R
halfwords with naturally aligned u32 input and output. No plane conversion,
padding, saturation or temporary buffers. Each valid call reads and writes
4 bytes per frame and uses disjoint source and destination.

Let C=L+R and S=L−R. Mode 0 halves stereo separation by emitting
floor((2C+S)/4) and floor((2C−S)/4). Mode 1 attenuates common audio
by emitting floor((C+2S)/4) and floor((C−2S)/4). Floor applies separately
after mixing, including negative fractions. The two channels therefore
compute floor((3x+y)/4) or floor((3x−y)/4), with x the channel itself.

The K entry `shape(src:Slice[u32], edit dst:Slice[u32], mode:u32)->u32`
returns 0 without writing for unequal lengths or mode > 1. Otherwise it
returns 1, including for empty buffers. The generated C function
`laser_shape` has a separate u32 runtime status, with zero for no trap,
and writes this application result through its fourth argument.

Private `matrix` uses x0=src base, x1=dst base, w2=frames, w3=frames/8
rounded down, w4=mode, w0=1 on return. Upper halves on W inputs are
unspecified and explicitly cleared. Assume checked lengths, mode, valid
initialized borrows and exclusive output. The leaf may change x0–x12,
v0–v7 and flags. No stack space, heap or spills in either leaf. This
excludes call setup, admission and observers. Preselected sizes were
16, 128, 257, 480 and 1024 frames in both modes. Timing belongs to the
separate comparison.

## Why the shifts work

[inferred] For signed x,y in [−32768,32767], 3x+y lies in
[−131072,131068] and 3x−y in [−131071,131069]. Each intermediate
fits i32 and the quotient fits i16. A negative total represented mod
2^32 adds 2^30 after division by four. Its low 16 bits are unchanged.
The K helper uses wrapping u32 operations, while the vector computation
widens signed halves and uses SHRN. Scalar tails bias x by 32768 via XOR.
Mode 0 adds the biased y. Mode 1 adds its 16-bit complement plus one.
This biases either numerator by 131072, so the final XOR after division
recovers both two's complement samples. The largest biased quotient fits
16 bits, making the final channel packing carry-free.

[observed] `probes.py` enumerates the bias identities for all 65,536
codes and checks shifted residues for every integer in the union of the
two numerator ranges. This reasoning checks arithmetic identities.
Mapping actual instructions and lanes to this math still depends on
the compiler and hardware tests.

## Replay

Run from a fresh copy of this directory containing the sources,
with the frozen executable available as `../laser` on Apple Arm64.

```sh
mkdir -p tmp
export TMPDIR="$PWD/tmp" LASER_CACHE_DIR="$PWD/cache"
python3 cases.py > stereo.cases
../laser verify stereo.lsrk --lean --json
../laser build stereo.lsrk --release --lean --emit-abi original --static-lib original/libstereo.a --json
rustc --edition=2024 -O -Ctarget-cpu=native portable.rs -L original -lstatic=stereo -o tmp/portable
tmp/portable
for listing in stereo compact
do
  ../laser query region stereo.lsrk "$listing.lsrm" --strict --json > "tmp/$listing.graph.json"
  ../laser test-region stereo.lsrk "$listing.lsrm" --replay stereo.cases --exact-body --caller shape --json
done
python3 probes.py ../laser
```

[observed] The separate oracle in `cases.py` starts with signed samples and
evaluates the C,S equations above. It covers all widths from 0 through 33,
larger blocks, the Cartesian product of 19 edge values, impulses at nine
locations, both channels at both extremes, invalid modes and unequal
lengths. Native portable K passed 128 cases. Both exact trials passed
all 128 end-to-end expectations, with 114 leaf calls, 14 early exits,
zero static graph diagnostics and the direct site checked.

| Listing | Direct words | Max step bound | Direct leaf BLAKE3 |
| --- | ---: | ---: | --- |
| stereo | 74 | 2576 | `f94dc43018a764fb267eca8c695ac67f13b1d1cca3bb7b7f0ea4eaffc9b5e9af` |
| compact | 60 | 2831 | `eb509fc5970f8c565954461445e8d9f2ed331b735f941085cd028710fedcb056` |

## What transferred

[observed] Both schedules use LD2 and ST2 and preserve the scalar tail
count across the vector loops. The primary `stereo.lsrm` branches on mode
once, sharing a channel sum in mode 0 and computing two signed differences
in mode 1. The compact schedule shares the tripling and packing blocks
by branching inside each iteration and selecting SADDW or SSUBW.

The ordinary K `mix` helper works. My attempted local machine
`bl pack_eight` was rejected by the instruction parser. Neither local
branching nor duplication establishes a callable machine helper with
a checked clobber contract or preserved return address. I wanted the
ability to state and reuse this packing helper. For the last 1–7 frames
I used W loads and a biased scalar calculation. The documented private
slice ABI offers u8, u32 and u64, so a natural signed halfword slice
and signed K arithmetic were unavailable in that ABI.

## Evidence limits

[observed] Portable Lean approved 5/5 CheckIr sites with no residuals.
Tier 1 alone deleted 5/6 checks and left a caller precondition. Removing
either caller guard reduces Lean to 4/5 with one residual even when the
command exits successfully. Adding 16-bit bounds to both `mix` inputs
leaves two residual sites. An output contract on the masked result
remains unproved. Lean proved that `matrix` returns 1, but failed to
propagate this to `shape` returning at most 1 until I added a redundant
runtime check in a probe. I kept the original source for timing.

Mutations in `probes.py` show that clobbering x2, moving the store
boundary to the tail and writing a high half without initializing the low half
fail strict inspection. A one-word tail overread and changing SHRN to
RSHRN fail replay. The successful native reports say `test_only=true`,
`proved=false` and `selectable=false`. They support these private
trials, with no universal proof of arithmetic equivalence or the host ABI.

## Separate comparison

The author used the frozen prototype. To replay with the stronger
checker, substitute a release build of Laser from this revision for
`../laser` above. The direct word identities stay the same. An added
probe checks invalid mode 2 with a full group and one tail frame after
the original 128 cases.

From this directory on Apple Arm64, use a fresh destination.
An optional second argument to the measurement script selects
a compiler revision, default HEAD. The script builds an offline
Git archive, checks the primary direct leaf against the author's
digest and checks every linked word before calling it.

```sh
python3 -B ../box/results.py pairs.csv
work=$(mktemp -d)
python3 -B measure_stereo.py "$work/comparison"
python3 -B ../box/results.py "$work/comparison/pairs.csv"
```

`pairs.csv` contains 14,400 paired batches. Each row retains six
alternating pairs of batch nanoseconds and the first round's order.
Divide by `reps` for per-call times. `side` is mode 0 and `center`
mode 1. Each link order has five placements and four processes per
placement. The summary uses medians of paired ratios per process
and resamples builds and processes within each order.

| arm | Left | Right |
|---|---|---|
| safe | checked machine K | safe Rust |
| neon | checked machine K | Rust NEON intrinsics |
| portable | exported portable K | safe Rust |
| repeat | checked machine K | identical call |
| leaf | private K leaf | checked machine K |
| bare_neon | private K leaf | Rust NEON intrinsics |

Here “checked” denotes a Rust caller enforcing lengths and mode
and deriving the group count. Rust borrows provide disjointness.
Rust controls have the same mode and length checks on these sizes.
`bench.rs` compares all methods on identical inputs before timing.
The hot input and output buffers together occupy 8N bytes, at most
8,192 bytes. There is no format conversion. This excludes admission,
proof construction, caller storage and the rest of an audio pipeline.
There is no shipping application baseline. Only the 74-word primary
schedule was timed.

## Packed alternative from review

`halves.csv` is a separate run after review. Its `neon` and
`bare_neon` rows use Rust's packed, signed halving control in
`controls.rs`. The original `pairs.csv` uses widening multiply.
Both compare to the same 74-word K listing. Compare paired arms
within each series only. The proof is about sample arithmetic.
Run it with the repo's Lean toolchain from this directory.

```sh
(cd ../../../lean/LaserCheck && lean ../../examples/direct/stereo/Halves.lean)
python3 -B ../box/results.py halves.csv
python3 -B measure_stereo.py "$work/packed" --halves
python3 -B ../box/results.py "$work/packed/halves.csv"
```

To check both Rust controls and native portable K on the same
oracle, run after generating `stereo.cases` and the `original`
library in the replay instructions above. In the first iteration
`halves` is unset, which selects widening multiplication.

```sh
for variant in widening halves
do
  rustc --edition=2024 -O -Ctarget-cpu=native --cfg "$variant" --crate-type=rlib controls.rs -o tmp/libcontrols.rlib
  rustc --edition=2024 -O -Ctarget-cpu=native --cfg controls --extern controls=tmp/libcontrols.rlib portable.rs -L original -lstatic=stereo -o tmp/both
  tmp/both
done
```
