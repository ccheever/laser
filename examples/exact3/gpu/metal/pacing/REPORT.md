# Metal pacing lane

This experimental port covers the six assigned files (2,695 Rust lines).
Two source files remain partial (1,271 lines). The four Rust test files
(1,424 lines) ran unchanged in the joined overlay. No source file is
claimed complete.

| Highest passed rung | Files | Lines |
|---|---:|---:|
| 3, partial sources | 2 | 1,271 |
| 3, replayed tests | 4 | 1,424 |
| 3, total | 6 | 2,695 |
| 0, 1, 2 or 4 | 0 | 0 |

The group is examples/exact3/gpu/metal/pacing on lane/gpu-metal-g-pacing.
The final ./check.sh exited 0 on Darwin arm64 with K 3214567e and Exact3
fa6a2bcc. The committed evidence.json records the commands and tool versions.
The standalone ./check.sh build also passed with no Rust tree at the
configured path.

## Results

* The standalone library built with 48 of 91 Lean sites approved and 43
  residual checks. The joined archive used 36 production modules and all
  50 shared records. Lean approved 601 of 1,082 sites in the full graph.
* All 503 Rust observations matched in 51 batches plus three private K
  tests on native O3, ASan with UBSan, Pilot and Node Wasm. The native
  binding matched 1,000,000 generated startup diagnostics.
* Replay caught 30 of 30 seeded changes. The adapter audit rejected
  all 17 correct-answer bypasses. The additional kmutate sweeps refused
  159 of 160 edits. The equality case at the wait cap is equivalent.
* Metal passed 247 tests with 5 ignored. Painter passed 60 with 7
  ignored. The counts match the stock suites. The 26 named unit cases
  in the three assigned test modules all passed. Host lifecycle passed.
* Nine optimized pairs with 1.2 million preferred-latency validations
  each accepted 600,000 per run. Wall medians were Rust 15.95 ms and K
  10.40 ms. Peak RSS medians were Rust 2,179,072 and K 2,113,536 bytes.
  This does not establish end-to-end frame performance.

## Remaining ownership

K controls the pacing row under lock, delivery, handoff, idle pause,
generation, bounded waits, claim transfer, source and fault decisions,
rate, latency, jobs, replies, grace and shutdown. The host still owns
the following work.

* In src/ffi/link.rs Apple registration, weak native references,
  exception boundaries, thread creation and joins, the run loop and
  synchronous channels need native lifetime and callback support.
* In src/pacing.rs mutexes, waits, weak probes, native drawable retains
  and public error storage cross callbacks. The executor still accesses
  the Rust slot payloads and the surface handler writes the presentation
  deque directly. Replacing them requires coordinated executor and
  surface changes beyond this group's files.

See the lane root BLOCKERS.md for compiler probes and the group's
NOTES.md for the changes needed from the lead. No shared schema change
or private Exact3 dependency copy is needed.

## Separate window instrument

The unmodified command was
`cargo test --offline --locked -p exact-gpu-metal --test pacing -- --ignored`.
Initial joined and stock runs both exited 1 on events / rate change.
The cycles and measured rates differed. Their full output is in
oracle/window-initial.txt and oracle/window-stock.txt under the group.
The corresponding failures follow in that order.

```text
FAIL events: rate change cycle 119: updates at 30.0 Hz after setting 60
FAIL events: rate change cycle 153: updates at 30.0 Hz after setting 60
pacing: 2 failures
FAIL events: rate change cycle 147: updates at 12.0 Hz after setting 60
FAIL events: rate change cycle 149: updates at 15.0 Hz after setting 60
FAIL events: rate change cycle 151: updates at 78.6 Hz after setting 60
pacing: 3 failures
```

The final joined run exited 0 with `pacing: 0 failures`. It covered all
200 rate-change cycles, the other events, teardown, idle and both
cadences. The instrument still reported missed frames. The earlier
timing failures remain unexplained. Timing stability is unproven.

A second nine-pair validation benchmark reversed the initial ordering.
The medians were 8.47 ms Rust and 9.39 ms K. Peak RSS medians were
2,195,456 and 2,113,536 bytes respectively. See oracle/baseline.csv
and oracle/bench-final.csv. Keep shipping Rust in place.

research.md in the group documents the harness corrections and their
diagnostics, including E0308 and a 30-second negative-control timeout.
The corrected harness completed every check.

The repository gate passed all four checks, including 22 of 22 budget
tests and 2,305 references with no errors or unchecked references. The
coverage rows match the lead's manifest and the pinned source lengths.
