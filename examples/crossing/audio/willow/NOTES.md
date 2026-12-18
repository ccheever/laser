# Willow on Darwin Arm64

Run `sh replay.sh` from this directory. It rebuilds both implementations in a fresh local directory, links the test twice, runs both, checks the linked push instructions and replays the machine probes. See `replay.log`. The original build used the following commands with a fresh output path.

```sh
export LASER_LEAN_CHECK="$PWD/../freeze/laser-lean-check" LASER_CACHE_DIR="$PWD/cache" TMPDIR="$PWD"
../freeze/laser build history.lsrk --release --symbol-prefix willow_ --emit-abi native --static-lib native/lib.a
clang -O3 -Wall -Wextra -I native test.c native/lib.a -o check
./check
otool -tvV check
nm -u native/lib.a
```

## Chosen representation and schedule

One raw PCM32 word per logical slot needs exactly 4C bytes. Interpret as signed only inside clip. The negative threshold uses wrapping subtraction from zero. A valid limit fits in i32 even when negated. Every legal start and end is aligned to a complete 32-word tile, so each iteration writes one contiguous tile and wraps only on equality. Peek subtracts age plus one in two bounded cases. Disjoint ABI buffers and a valid out pointer are caller obligations.

The K loop borrows two tails and repeats their length facts once per tile. Lean accepts all 135 CheckIr sites, with no_alloc and no_trap on every function. The linked loop has no extra branches for the two view guards. Each half stages 16 words before storing any. This gives four data vectors alongside two thresholds. See `linked.txt` lines 57–80 for four paired loads, eight signed minima, eight signed maxima and four paired stores per tile. No undefined symbols in the archive. Simple forward clear became a call to bzero, so the selected clear enumerates tile high indices and emits four paired stores per tile.

## Limits and counterexamples

The source controls storage and groups of loads and stores. Physical registers and instruction order remain compiler choices. The ordinary release build selected the displayed instructions on this Mac. Lean checks the portable safety obligations under entry assumptions. Functional correctness, termination, the generated native code and performance remain outside that proof.

* `../freeze/laser query machine probes/bits.lsrk bits` accepts the OR block. `../freeze/laser query machine probes/min.lsrk min_lane` and its max counterpart reject the fixed instruction. Demanding `--prove-asm` also fails before selection.
* `../freeze/laser query region control/history.lsrk probes/min.lsrm` explicitly rejects smin. Substitute max.lsrm or dup.lsrm for smax or scalar broadcast. These are syntax probes only. They never run or implement the complete operation.
* `trials/failed32.lsrk` failed the Lean cutpoint check. A 16-word run using direct indices in `trials/scattered` led to scattered lane loads. Reusing the checked tail lengths and the scalar clip helper made the selected source both shorter and verifiable. Files under trials are intermediate experiments.

## Evidence

The external C harness checks 40 capacity and length pairs with 70 pushes each, including arbitrary aligned starts, exact seams, wraps, changing limits, signed extrema and one-off boundary values. It checks every age, unchanged samples, untouched history and invalid requests. Five additional cases end the buffers at inaccessible pages, with input marked read-only.

`control/history.lsrk` retains the same representation, clear and peek but splits push at the seam and uses a scalar K loop. Both pass. The original nine local observations per size are in `bench.txt` and `control/bench.txt`. Each row starts at zero, the seam or the last tile and cycles the cursor. Median push-plus-eight times in ns for the three sizes in brief order were 9.28, 27.02 and 690.43 for the candidate versus 11.86, 27.09 and 666.99 for the control. The large case regressed in this sample. Input is reused, ages are fixed, runs are sequential and variability is substantial. No speedup or parity conclusion, and no Rust or assembly comparison available here.
