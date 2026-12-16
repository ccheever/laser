# GPU web fixture audit response

## Round 3 (AUDIT.md)

All numbers below come from the check run on compiler 3214567e
(Update 7) on 2026-12-15 and are copied from evidence.json. The
same check had passed on 91ed8193 (Update 5) with one Lean site fewer
approved.

### G-new1: the one-byte-short refusal

test_wf_one_short in oracle/private.lsrk lends 63 bytes to a case
frame that needs 64. It requires the needed size back with the first
byte untouched, then the exact size must write the frame. The audit's mutant (`dst.len` to `dst.len+1`) is
now the last row of oracle/mutations.tsv. The three-arm check refuses
it with one failing test.

### G-new2: vendored base

vendor/base/codec.lsrk now equals snapshot 006. check.sh compares
every vendored base file with every snapshot and fails unless each one
matches 006. vendor/device/*.lsrk equals the copy in gpu/painter, which
predates the current gpu/device files. No device file comes from
base/, so 006 does not cover them. Updating them is a separate port
and this round leaves them as they are.

### Bypasses and counts

run.py now replaces the K calls for scene, scene_at, case and wf_file
in turn with fixed answers. The integrated run must fail each time
(bypass_rejected lists all four). The client case count is read from
the client's output and must be above zero.

### Generated inputs

The crate has no parser entry point. wf_scene, wf_scene_at and wf_case
take integers and wf_file takes a file number. The profile client
covers the slot boundaries in debug and release. The R11 million-input
rule therefore has nothing to apply to here.

### Mutations

kmutate seed 17 with 150 mutants on frame.lsrk and every candidate
(69) in replies.lsrk: 2 and 10 survivors. All are recorded in
mutation-survivors.tsv. Two survivors at replies.lsrk lines 27 and 28
looked like changed comparisons. Rerunning them by hand showed they
mutate the failure return value. The comparison mutants are refused.

### Results on 3214567e

25 K tests (20 Rust vectors, 5 private) pass in native-o3,
native-asan-ubsan and pilot. 25 pass in wasm32. Lean: 434 approved
and 292 residual obligations. 16 seeded mutations are refused. 11
debug and 11 release profile cases match Rust, 2 files are byte
identical and 12 client cases pass. Through the adapter
exact-gpu-web-fixture passes 2 tests, and exact-gpu-wgpu passes 104
with 2 ignored on this host's adapter. src/lib.rs moves to rung 3.

## F1 — GPU availability

The frame library row is now rung 2. The audit host reported
`no adapter` for both implementations. Its dependent result remains
unconfirmed. The replies writer and two replayed files keep their
integrated evidence.

The check still runs the full WGPU suite. On a missing adapter it
also runs that suite on a fresh copy of unmodified Rust. Both must
report the missing adapter and the same failed test names before it
records unavailability. No dependent passes are claimed in that case.
A different failure makes the command fail.

## F2 — Panic payload

The new profiles client reproduced the unwanted assertion prefix for
kinds 4, 8, 9, 255 and u32::MAX. A zero size from K now triggers the
literal `unknown acceptance case` panic. The check compares the actual
panic payloads with unmodified Rust in both profiles.

## F3 — Overflow in release

Before the fix, release Rust returned a frame at slot 268435456 while
the adapter panicked. K now has a wrapping entry point as well as the
checked one. The debug adapter selects the latter and the release
adapter selects the former. Both call the same frame builder. The
profile client compares full encoded bytes or a panic string for
42,949,671 through 42,949,674, 268,435,456 and u32::MAX. A K replay
checks handle 1,073,741,824 in the reported example and handle 4 at
the first overflowing slot.

## Mutation coverage

The last six rows of oracle/mutations.tsv change the instance length,
uniform offset, buffer usage, vertex offset, coordinate divisor and
checked slot guard. The three-arm check requires a failing test for
each. The independent sample uses kmutate seed 17 on both files.
The three unchanged outputs in replies.lsrk concern unused arena
capacity, the unused input extent of the generator and the web
validation flag. See mutation-survivors.tsv for their scope.
