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
