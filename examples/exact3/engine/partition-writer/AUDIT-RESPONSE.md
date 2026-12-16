# Partition writer audit response

The review confirmed the ownership of all 29 files. It found three
evidence or dependency gaps and four small worker entries worth revisiting.
The lane keeps the rows at rung 3. Only the coordinator awards rung 4.

## F1. A recorded call did not prove the adapter used its result

The earlier 77 bypass count is withdrawn. The injected return skipped the
marker write and the assertion checked the missing marker. That could
never establish that a Rust consumer needed K.

[The new gate](oracle/calls.py) derives the distinct entry set from the
adapter and requires exact agreement with [the consumer list](oracle/consumers.tsv).
It runs the named tests and example on stock Rust first. The regular
unmodified Cargo suites remain separate. The challenges use additional
paired probes to observe private state and host arguments where needed.
The example is checked by its process outcome. A libtest case must run
exactly once. Missing cases, timeouts, build errors and unexpected exits
fail the gate.

For each of 76 entries after F4, an isolated process changes the first
successful return or writable buffer after the real K call. The same
consumer must now fail. The trace must show the same inputs and clean
K outputs, and the changed answer must actually differ. An ignored K
result leaves the consumer passing, so the gate rejects that adapter.
The check uses one instrumented Cargo build with a separate process
and one active fault per entry.

The two bypass controls use a known-good reply for the exact call,
including writable buffers, taken from the baseline that passed the stock
expectation. One returns early. One calls K and then overwrites the
changed answer. Both must pass the consumer test and be rejected by the
same dependency check. These fixtures are specific to the tested inputs.
The extra Writer::unanswered seed recompiles an adapter that keeps the
call but computes the answer from occupied Rust payload slots. Its
ordinary test must pass and the dependency gate must reject it with

```
pw_count: consumer still passed after K result changed
```

This checks one consumer and one call per entry, not every possible call
site. The inventory, individual cases and refusal counts are in
[evidence](evidence.json) under rung3.calls.

## F2. Exhausted at the served sequence limit

Before the fix, changing only the served guard from MAX to MAX-1
passed all 47 tests. The paged writer has a separate guard. The new
test_pw_exhausted drives dispatch event 17 with a successful head read.
MAX must yield action 24 and preserve the pending successor and grant.
MAX-1 must yield 18, publish MAX and advance the grant exactly once.
The targeted M5 mutation now fails test_pw_exhausted. The implementation
already matched Rust. [The overflow comparison](oracle/overflow.rs)
also compares head.checked_add and grant advancement with the adapter,
including state after a caught panic.

The two review edits considered equivalent on ordinary calls also have
tests. For M7, test_pw_stream_carry advances synthetic SHA state to MAX
and over it. For M9, test_pw_origin_refusal checks the same more flag
with success and refusal. The latter is a defensive K protocol test
since the host normally clears that flag on failure. All three edits
are in the default check.

## F3. The collection API copy lagged upstream

Refreshed store/collection-api/lib.lsrk and copied base text and digest
from snapshot 007 unchanged. [The join](order) selects base_scalar and
base_validate for the upstream UTF-8 implementation. The shared refresh
tool checks current base contents. The runner compares all nine other
vendored files byte for byte with their defining ports before building
and records their hashes. The byte comparison exercises invalid UTF-8,
collection IDs, equality and both SHA input modes against Rust.

## F4. Worker decisions

The start entry now checks the Unix root separator from the first path
byte. The run entry examines the queue, stop state and priority to select
a slot, an idle turn or termination. The old report inversion was
folded into wake suppression. The discarded-count entry reads the
cancellation count retained by K and combines it with the service's
held count. On carry, the host applies Rust's overflow behavior.
[The worker probes](oracle/worker_probe.rs) cover transfer, wait, wake,
release and join. The full check compares all four combinations of
overflow checks and debug assertions for grant and close counts.

## Cross-cutting checks

Source lists, rank indices and descriptor offsets now use wide cursors.
The adapter lends bounded name, ID, field-number and Wire windows. A
collection ID still rejects a component longer than the Rust format's
u32 length. No serde decoder or floating-point math is part of these
writer bodies. Rust owns typed payloads, callbacks, host synchronization
and dependency operations as specified in [coverage](coverage.csv).
The K build uses committed files only. The shared replay changed, so the
mutation sweep covers every local K implementation again.

## Additional mutation findings

Two sampled changes in served.lsrk survived the first sweep after
review. Replacing the disjunction in pw_finish with a conjunction
defeated both fencing conditions. Changing the conjunction in pw_checked
to a disjunction refused a valid open. The new test_pw_finish_fences
checks codes 0 through 11, including both fencing outcomes, the adjacent
codes, open status and the reset of the wait counter. The new
test_pw_open_and_cut checks valid and invalid names and cuts. Each
mutant failed its new test in isolation. Both are now default seeds.
The next integration merge also changed two engine API files outside
the declarations selected by this crate. Both copies were refreshed
and the joined writer source remained byte-identical.

## Verification on Laser 3214567e

The [results](evidence.json) cover 230 stock release cases, 236
K-backed writer cases and 45 dependent cases. The gate rejected every
early return and override across 76 entries. It also rejected the
separate retained-call Rust answer for pw_count. Each of the 53 replay
tests passed on native, sanitizer, Pilot and Wasm builds. All 24 targeted
mutations failed a test. Of 360 sampled edits, 352 failed tests, five
were malformed and three have [equivalence arguments](mutation-survivors.tsv).

One device mutation run was invalidated. I reran that input and then
the entire targeted set, retaining the completed release suites. The
[run history](research.md) records the interruption, the hashes checked
on resumption and the separate verification of all nine saved sample
logs. This comparison ran on Linux x86-64. The updated macOS path has
not been exercised here. No scoped row is partial or untouched.
