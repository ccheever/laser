# Balance experiment

The slice checks the exact-layout-unit fit rule at both adjacent floats.
It passes 50 comparisons, three-arm testing and Wasm execution.
The full workspace offline build failed on an unrelated Git dependency
(`can't checkout from https://github.com/expo/ibex3`). The reduced Cargo
workspace compares each copied source directory with the pin before use.
The local Apple SDK's arm64e.x1 entry failed to link with ld64.lld and
Apple ar rejected rcsD. The harness selects the system linker and llvm-ar.

Baseline plan before timing: run complete three-line selection over a
fixed prefix vector repeatedly, warm up both, alternate order and check
all results. Record raw durations, repeated Rust as noise control and
memory for working storage. No production replacement claim.

## Integrated checkpoint

The final differential replays 46 jobs including callback results, budget
and output order. A separate native comparison checks 254,808 polls, with
32 cancellation runs and a small-buffer retry. A repeated endpoint mutant
initially survived because the invalid case also missed the terminal index.
The invalid pair now ends at the right index and all 29 retained mutations fail.
The first dependent link failed with E0463 for laser_balance. Supplying
the generated rlib directory as a dependency search path fixed it.
The layout-block suite passed three tests with two hourly ignores.

K implements the exact-layout Budget rule in search.lsrk and the fit and
pixel conversion subset of exact-layout-unit in layout.lsrk. Unlike the
earlier page experiment, a single outstanding pair is sufficient. The
fixed-width job and explicit slices let the adapter lend raw space without
retaining a callback. A table too large for one u32 slice cannot finish
through this interface. K handles skipped searches above u32 with u64 endpoints. The
adapter supplies actual backing and boxes and the caller supplies widths.
Lean approved 30 of 82 production sites on each target. Remaining runtime
checks include cursor arithmetic and row indexing.

On Apple arm64 the check.sh bench workload selects three lines over 65
opportunities 500 times per sample, checking every answer. Times are
microseconds in Rust, K, Rust control order. The first two alternate
execution order. Cargo release and Laser release include allocation and
drop. Samples below use rustc 1.100.1 after the audit.

```
6991 12111 6995
6986 12083 6986
8006 12081 6983
6986 12079 6985
6985 12090 6985
6985 12088 6987
6987 12074 6986
```

K was slower in every pair. A separate allocator run measured peak
requested live bytes above pre-call storage at 2,672 Rust and 1,760 K
including supplied buffers, excluding stack and allocator overhead.
No performance claim for integrated shaping follows.
