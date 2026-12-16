# Balance experiment

The slice checks the exact-layout-unit fit rule at both adjacent floats.
It passes 99 comparisons, three-arm testing and Wasm execution.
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
and output order. A separate native comparison checks 284,078 polls, with
32 cancellation runs and a small-buffer retry. A repeated endpoint mutant
initially survived because the invalid case also missed the terminal index.
The invalid pair now ends at the right index and all 30 retained mutations fail.
The first dependent link failed with E0463 for laser_balance. Supplying
the generated rlib directory as a dependency search path fixed it.
The layout-block suite passed three tests with two hourly ignores.

The shared/balance.lsrk module implements the exact-layout Budget rule
and the fit and pixel conversion subset of exact-layout-unit. Unlike the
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

## Compiler 3214567e49a7c269f30b969994aa3e2fde1541a2

The unedited check passed on this pin with 50 fit comparisons, 74
selections, 254,808 polls and 30 of 82 Lean sites approved per target.
Adding signed subnormals to the callback corpus changes which candidates
reach the next row. The same 555 schedules now take 284,078 polls. Both
fit arguments run through the cross product of positive and negative
zero, both infinities, NaN and both subnormal signs. The table and prefix
comparisons include 224 selections plus two wide skips. The public
outputs are booleans and endpoints. The oracle compares them exactly.

The trace recorded 12 calls for select and the same 12 for callback
search, plus a call to balance_wide. The control run got the right
result from stock Rust and failed its binding trace. The seven K tests,
their vectors and both production files are unchanged. The retained
kmutate samples on 378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe reject
eight layout and 40 search edits after the earlier audit fixes.

### Release smoke run on this pin

The same workload gave these microseconds in Rust, K, Rust control order.
The shared host was noisy. The medians were 7211, 12887, 7219 respectively.

```
16570 12944 7328
7211 12861 7209
7161 12894 7219
7212 12881 7144
7211 12887 7397
7205 12850 7162
7153 12888 7310
```

Peak requested live bytes were 2,672 for Rust and 1,760 for K.

## Round 3

The 35 retained changes failed on the new inputs, including five
independent constructor and publication mutations. The cost limit
can be tested on a tiny buffer before any large allocation. A change
in the successful K publication now has to reach the public Rust
result. Nine K tests passed on each backend and Lean approved 30 of
82 production sites on both targets.

The same release workload on the audit pin gave these microseconds
in Rust, K, Rust control order. The three medians were 7187, 12209, 7222.

```
7678 12167 7252
6743 12209 7080
7187 12186 7021
6948 12282 6943
7223 12291 7222
6827 12329 7817
7989 12058 7781
```

Peak requested bytes were 2,672 for Rust and 1,760 for K.

## Shared search for layout/corpus

The previous layout.lsrk and search.lsrk were concatenated at build time.
A consumer needed a module it could import on its own. The public
[balance module](shared/balance.lsrk) keeps the same function bodies,
field order and types. I compared the two versions after removing
comments, blank lines and the added public visibility. The adapter and
K clients now compile the same source.

The [client](oracle/client.lsrk) checks the public import across a
pending measurement, the six-line limit in layout/corpus and a skipped
job with a terminal index above u32. In a separate directory with no
Rust source, nine replay and state tests and three client tests passed
on native O3, ASan/UBSan, Pilot and Wasm. This tests the provider.
The corpus caller still has to vendor the file and supply painted widths.

A mutation that changed an answered measurement to an unanswered one
made the synchronous client loop. I stopped that instance and gave
the client probe the same ten-second deadline as the replay probe.
On a fresh run, the vectors refused 21 of 40 sampled edits. The full
probe refused the other 19, including the nonterminating client. Of
35 retained edits, replay rejected 34 and the native comparator rejected
the remaining size guard.
