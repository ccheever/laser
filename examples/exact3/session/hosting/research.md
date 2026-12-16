# Session hosts

## Candidate creation

The eight reference traces in oracle/candidate.tsv come from compiling
the original replay.rs against a deterministic carrier and temporary
directory double. The trace ends before a successful directory moves
to the verifier. The full error from a failed mkdir is OS-specific, so
the vector records its origin. The driver forwards that error unchanged.
The first run passed ten cases on native, forced checks, Pilot and wasm.
A deleted cleanup and a wrong epoch comparison each failed the replay.

The candidate has one outstanding request. It retains the original error
stage during close. Directory creation and removal and carrier callbacks
remain platform operations. A cancelled acquisition still owns the
returned resource until close. No source from directory.lsrk or
layout_graph.lsrk was needed for this sequence.

## Baseline protocol

Measure checkpoint digest updates over the same rotating journal inputs
in optimized Rust and K. Alternate order, compare final checksums and
report raw elapsed nanoseconds. Both borrow the input bytes and update
one u64 without heap growth. Include process peak memory and an
identical Rust control. This measures a kernel, not a session.

## Journal and host storage

Use base snapshot 007 for text, digits and the host writer closure.
The direct dependencies are exact-session-host lib and writer, its
engine model, and exact-session-api checkpoint. The host and session
API files have private helpers so joined/ points to the original vendor
bytes. Shared numeric rows hold points, wake registrations and chains.
The scoped index resolves all four key fields even in a one-bucket
table. Lookup of an actual reply additionally checks kind. The K row
loans grow outside a call, and the Rust-facing projection still owns
the original typed payloads and callback storage.

The first digest baseline in bench.json used 12 paired samples after
one warm-up. Median Rust, K and Rust control times were 1,258,042,
1,535,626 and 1,241,562 ns. The same process peaked at 1,638,400
bytes. Scheduler noise includes a 13 ms K sample. This provides no
evidence of parity or integrated application performance.

## What the differential checks cover

The native64 and wasm32 Lean checks each approved 229 sites and left
96 residual. Optimized native, ASan with UBSan, Pilot and Wasm each
passed 286 cases. The renderer uses 8 candidate traces, 230 journal
vectors and 31 distinct calls observed in real tests. The remaining
17 cases check private state, failure, order and boundaries.

The live observer is a second scratch build. It wraps four stock
methods and records the test thread, numeric inputs and result tags
after the stock call. Two captures produced the same 179 distinct
thread and call pairs. Deduplication loses order and multiplicity.
These are projections of journal decisions. They cannot establish
equivalence of a web session or an entire sequence. The full stock
and linked Cargo runs use the original test files without this tap.
A separate test-only module in scratch exercises the real private
owners and captures the 230 vectors. Both versions produced the same
file. The release and host order checks also cover unpublished state
that a successful CLI result would hide.

On native, one million deterministic iterations compared path acceptance
and carrier splitting, checkpoint formatting and parsing, digest and
sample lookup. The checkpoint and digest functions compile directly
from the pinned Rust definitions. The name oracle uses Unix Path
components. This leaves non-Unix path handling untested. Another
10,000 mixed updates checked the ordered name bytes, offsets and
insertion slots against Rust BTreeSet after every operation.
The K registry keeps a concatenated byte buffer and exclusive end
offsets. Binary search avoids a scan during ordinary reads. Insert
and remove shift the suffix, a cost absent from Rust's tree. The
caller grows the buffers, so this is partial storage ownership.

## Faults and omissions

All 11 permanent changes in oracle/seeds.tsv failed the three-arm
test command. Omitting each of the three candidate bindings separately
also failed its adapter trace. The scratch sweeps sampled 120 mutations
across six files. The last reports rejected 40 of 40 in replay, 40 of
40 in releases, 8 of 8 each in hosts and operations, 7 of 8 in journal
and 15 of 16 in names. See mutation-survivors.tsv for the two redundant
guards. These samples do not establish exhaustive branch coverage.

The first release run missed eight changes. Lookup used to return
a matching key before it checked the next link. Validate the link
before accepting the row, reject cycles and check both the storage
bound and the reserved index. The first host run missed an empty
handle and replacement of a different name. The repeated runs cover
these paths. Both initial reports remain in oracle/*-first.tsv.

The mutable release slice has to stay mutable through read-only lookup
as the compiler cannot reborrow it as an immutable row view. A nested
request also needs a local copy before incrementing its serial. The
lane blocker report includes the reduced examples.

## Remaining ownership

The offer uses session, epoch and serial to reject a stale completion.
An accepted file commit survives a reload failure. The driver holds
the real stage and carrier while the K operation is pending. The
host_edits dependency in PLAN has no published implementation here,
so the actual inverse splice and checked edit remain Rust operations.
The host dependency supplies K verdicts, selection decisions and a
writer. Its full Record, Answered, Identity and nested wire types
continue to rely on Rust. The marker for secure typing has no payload.
The ordinary sent objects, read values and Debug fields still live in
Rust. The named slots hold typed carrier objects and physical wake
registrations. The adapter supplies those resources and their lifetime
through the resident. K makes the replay and cleanup decisions.

The release chain uses a local integer mixer and one-based links.
Checkpoint formatting comes from session/api. The condition and
wake providers come from waits and carriers. Neither the web driver
nor the Rust Contract callback has a local substitute.

## Joint build and verification

oracle/join.py --replay assembled nine groups and used only the hosting
test functions. Both targets approved 3,712 sites with 2,420 residual.
All 286 cases passed on each arm and on Wasm. The archive replay uses
a custom stack-size argument that the compiler rejects when an arena
is lent between modules. Using the default linker worked here.

The scratch overlay audit regenerated all adapter files, manifests
and the archive and compared their bytes. Of the 220 existing Rust
sources under session, 217 were unchanged. The three changed files
are the assigned implementation paths. No Rust test file was patched.
The compile caught one shadowing error where offsets had hidden the
scoped replay points. Keeping the two loans distinct fixed it.
