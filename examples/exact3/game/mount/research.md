# Mount study

The approach follows LLP 0041 on ownership across suspension, LLP 0037
on checking publication counts and LLP 0041.004 on explicit portable
widths. As in examples/game, the ABI is generated in scratch. Directory's
native arena owner cannot implement a portable shared mailbox. The frame
thread lends K flat words and retains the callback handles. No cross-call
pointer into a loan is stored.

## Forecast wait

The harness links the stock release crate. The first calls use the
command-only deadline from tests/forecast.rs and the initial clock in
tests/drive.rs. Additional cases cover deadline precedence, interruption,
saturation and a seeded sweep. The first empty corpus comparison refused
the missing fixture (AssertionError). The saved fixture is stdout of the
stock driver. K reads one clock sample per resume and has no allocations.
These vectors do not measure OS timer accuracy or scheduling fairness.

The host and device K sources are unmodified vendor snapshots. The external
World, Recorder and FrameExecutor used by the integration tests remain
real trait implementations supplied by the caller.

## Ledger and first baseline

The law driver reuses the Rust private ledger unchanged. Its test caller
records the actual per-seed streams, including command-only frames and
duplicate receipts. A rolling u64 comparison covers ordered picture times,
grades, input readings, outcome counts and retained count. A collision is
possible. The partial admission row instead compares each result directly.
One FIFO replaces separate deques. Settlement compacts later stamps, making
its worst-case move 703 words. The frame loan includes a second 704-word
buffer for synchronous output. No timestamp payload is allocated per frame.

[Raw pairs](oracle/baseline.txt) are the first forecast_due run. Alternate
which implementation runs first and compare elapsed time for the same
200,000 already-due deadlines with the update enabled, checking every tag.
Neither loop allocates per wait. The size readout contrasts a full Rust host
with K timing words alone, excluding the native callback and public storage
both need. The timing includes different callback and ABI costs and heavy
shared-host noise. It does not establish parity.

## Mailbox, windows and records

The endpoint probe records refusal precedence, sticky end timeouts,
sequential window identities, reserved detach and completion on receiver
drop. A mutex guards the K metadata and an array of opaque payloads. This
changes contention relative to atomic charges plus sync_channel. No host
callback runs under the mailbox lock. A completion retains its own condition
variable after release. The record exchange keeps the original atomic
ordering and try-lock discipline. The K tests cover index transfer but
are not a concurrency proof.

## Frame integration

A single continuation stack covers open, stepped and continuous operation,
close, recovery and exceptional drop. The return of each external call ends
the prior loan. Replies occupy five words each. A single classification
pass records the best receipt in the pending picture itself, indexed by a
scan of at most ten slots. Zero pending pictures bypass indexing altogether.
The generation's surface runs use a binary search and grow at K's request.

The first captured comparison printed `AssertionError` on equal-length
31,536-row traces. Four cases dropped the replacement after the refusal
instead of before it. For example the stock sequence ended with
`device dropped`, `output Refused(Refusal("unsupported surface transform ROTATE_90"))`,
`world dropped`. The adapter put device dropped last. K now issues ABORT
before REFUSE to release any pending binding, replacement and arrival.
The generation changes only after shader registration succeeds.
The unmodified default tests passed even with this defect.

## What the checks establish

The release library has 548 of 1,291 check sites approved, with 743
residual checks. The 85 test functions passed on native optimized,
ASan/UBSan with forced checks, Pilot and wasm under Node. Both suite
verification runs report 1,126 approved and 758 residual. The forecast
driver has 55 rows. The 12 endpoint observations are checked against
Rust and expressed as cases in endpoints.lsrk. Sixteen ledger histories
and one partial prefix supply 17 more rows. The portable drive replays
the command-only upload order. Private probes also exercise invalid
occupancy, mismatched generation, expiry and a receipt for another
surface. The host callback stream for the full scheduling suite is a
native comparison. Only the selected drive and probes run on every target.

Cargo passes 123 mount tests with two ignored, plus 37 hosted tests on
both sides. All 118 drive cases under exact_game_two_contacts are checked
separately, including the 116 default cases. The single-thread instrumented
run compares the uncompressed bytes, preserving callback order within each
test. 106 of the 116 cases emit the instrumented operations. Removing the
step call from a private copy must fail the normal forecast test with
`assertion failed: matches!(mount.turn(Duration::from_secs(1)).unwrap(), Turn::Frame(_))`.

The ignored holder timeout runs explicitly. The other ignored test calls
mutations.py, which requires exact Rust substrings and launches a separate
unlocked Cargo build. Its 62 Rust edits are inapplicable after removing the
bodies. The harness checks all 55 distinct target case names against both
successful runs. This cannot show rejection of those 62 faults in K.

## Misses and limits

Early sampling printed `SURVIVED forecast.lsrk:49` for equality changed to
inequality, and `SURVIVED ledger.lsrk:69` for an inclusive move boundary.
The forecast driver did not inspect routing. The ledger needed a waiting
prefix on promotion. The new probes reject both. A separate bad test
fixture returned `laser_test_gm_guard returned status 0 and value 0` and
the mutation runner stopped with `the command does not pass on the
unchanged copy` for two files. Supplying the command count fixed the
fixture. Seed 1 samples one mutation per implementation file. Moving a
line or adding a branch may change the sampled fault. This is limited
evidence about the failure branches.

The native Apple dependency failed with `cannot execute tool 'metal' due
to missing Metal Toolchain`. The two overlays both use the simulation
portion of Greybox. Desktop surfaces and real GPU timing remain untested.
The contact run uses the optional configuration on the native target.
Neither the clock driver nor the holder timeout covers all thread schedules.

## Authoring and dependencies

The local pieces replacing standard library behavior are the bounded
timestamp FIFO, ring positions and credit, surface lookup, three-buffer
ownership transfer, saturated time addition and duration conversion.
No external Rust library body or temporary Exact3 substitute is linked
into the K implementation. The public host and GPU dependencies retain
their native implementations at the trait boundary. The vendor snapshots
are unchanged. Only host/types and host/view enter the portable build.
Plain record imports cannot express these f32 view fields across modules.
The join also keeps the ABI, constants and continuation helpers together.

The request protocol has a cost. It takes many short calls, repeated
encoding of replies and 13,824 bytes of fixed frame storage before surface
history, queues, payloads or driver objects. Mutex contention, callback
overhead and worst-case stamp compaction merit measurements in a live
host. The bench compares one already-due decision. Its 192-byte Rust
Forecast includes public data and callback storage. The 40-byte K timing
subset excludes those. Neither size measures total process memory.
