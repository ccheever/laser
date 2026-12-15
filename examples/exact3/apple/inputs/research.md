# Apple inputs study

## Deadline

The first differential uses the exact Deadline declaration and arm
function extracted into a scratch Rust unit. The harness harvests the
four explicit arm calls in tests.rs and adds suspension readings,
boundary values and a deterministic 32-sample sequence. The linked
comparison separately resolves exact-apple-inputs with Cargo. The K build
uses the unedited engine/api types and no Rust source.

The first seed run reported `4 seeded, 3 refused, 0 timed out, 1 SURVIVED`
for wait >= 0 changed to >. A new input (-0, -1, +0) then gave
`FAIL test_ai_deadline_11: pilot=Ok(0) arm1=...0 0 arm2=...0 0`,
49/50 passed. Rust's leeway was positive zero. The strict comparison
now selects positive zero for either sign of zero. The same edge is
covered for tolerance. Both optimized and debug reference copies agree.
Nonfinite readings exercise the unordered branch. NaN bit conversions
in K canonicalize payloads. Input NaN due times are outside this sample.

Lean checks the two stores. The caller loans two output words and
unpublished cells stay untouched on absence or short capacity. The
output pair, unlike the optional Rust value, needs a capacity check
at the ABI. There is no heap allocation in either deadline computation.

Nine alternating pairs of 500,000 calls each follow (Rust ns, K ns,
digest after the call count). Rust inlines the extracted function.
K includes the generated FFI boundary. The first benchmark's rotating
XOR cancelled to zero over a repeated cycle. This rerun uses a rolling
multiplicative hash. Neither shared-host scheduling nor a combined RSS
measurement isolates a speed or memory difference.

```
500000 4600333 92683417 17700575094605021184
500000 30949167 28385416 17700575094605021184
500000 4554833 73684459 17700575094605021184
500000 70483750 15795333 17700575094605021184
500000 72361375 60169500 17700575094605021184
500000 74384209 56668792 17700575094605021184
500000 40848291 36557375 17700575094605021184
500000 69051083 86760000 17700575094605021184
500000 71118541 106047791 17700575094605021184
             1949696  maximum resident set size
             1196392  peak memory footprint
```

## Captured operation boundary

The isolated engine supplies the first verdict, returns Idle on the
second run and can advance the recorded index independently. Rust runs
the original run_recorded, run_captured, drain and run_wake bodies.
The trace includes settle counts. Dialog vectors run the original batch
validator with a collecting callback and all pairs of action tags. This
is weaker than the production engine. It cannot prove the loader's clock
behavior or callback lifetime. The archive still owns C objects, error
formatting and macro expansion. Construction and field checks have
limited direct tests. The adapter overlay only replaces named bodies.

The fixed join uses API types and base 006 text validation. The scene
and loader type declarations and worker sources are unchanged dependency
snapshots. Only files listed in order are in the current K binary.
Apple session has no K sibling. The isolated Probe and SessionLoader
in oracle/edge.rs provide deterministic completions only in the oracle.
The crate still needs a real session, loader and worker for integration.

## Worker state and callbacks

The worker oracle reuses the original KeyCompletion, Recovery, Publisher,
Projection, receive_requests, admit_signal and publish_haptics code with
local typed payloads. It takes the key steps from worker_tests.rs, includes
zero and u64::MAX requests and varies cancellation overlap, retries and
the order of start, drain and cancel. The two queue classes have separate
ownership. A haptic batch is lent as bytes only for the append. A reply is
an opaque Rust value, so K returns a retention mask to apply before
publication. The cancellation scan uses quadratic worst-case comparisons
rather than the BTreeSet cost in Rust. There is no performance claim.

The K module projection has explicit capacity failure and ordered
compaction. The exact_mac_modules configuration still needs registration,
pending lease collection, Swift delivery and foreign payload destruction.
It has no default Rust test. The Mac identifier helper compares the
concatenated name bytes and slot boundaries. The Rust scene still owns
the frames. The wider worker retains mailbox and engine objects. Only
named adapter fragments execute in the mixed run.
