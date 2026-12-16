# Provider lookup

The first slice used base snapshot 002. The final gate uses 003 for UTF-8 and Unicode whitespace. Check the Rust
answer first, then time 10,000 calls per arm in alternating order. Pair zero
warms the code. Record elapsed nanoseconds and joint process peak RSS on Linux.
Storage is borrowed and the K function allocates no heap. This comparison
includes the ABI but excludes setup and cannot establish integrated parity.

## Transcript and keys

K requests a shared lock and releases it after each operation. The caller
lends space for a tentative
copy of the session. K assigns offsets and entry IDs, grows the live prefix,
moves queued input and retired entries, and records the model for an active
turn. An insufficient loan discards the copy and retries with larger loans.
This increases peak storage and does extra copying per event. Slots 16 and
17 carry pending writes. The host performs each write once after admission.
A key update affects memory even when a write fails. K sequences OS permission and close requests and formats OS errors. The
host supplies descriptors, error text and synchronous completions. K owns lookup, trimming, masking,
ordered insertion and deletion and preservation of unrelated lines.

PNG uses one uncompressed DEFLATE block, base snapshot 003 for CRC and
a local Adler sum. Rust decodes both files and compares RGB digests. The
compressed bytes differ. Session vectors compare transcript metadata,
token counts, approval state, queue presence and a digest over selected
entry fields. A collision, a block-only difference or an untested event
sequence can escape. Fixtures use synthetic key values and clear provider
variables in the harness process. The direct cases include stale approval,
interruption and sequence replay. The original eight tests exercise real VT
and filesystem behavior. No downstream crate exists for rung 3.

The host projects Markdown through the vendored K library and converts
its word stream to segments. K emits blocks and assigns IDs after joining segments, including the empty
fallback. Rust marshals public shapes,
groups projections, maps the source name and starts scrub passes. NUL and
LF delimit table cells. Host paths and clone lifetime stay in Rust.
The missing K terminal prevents a standalone interactive build.

## Host boundary and shared types

The unmodified tests use real generated terminal links and the Rust
terminal. The gate also links the interactive binary with the adapter.
It does not drive a live TTY. Build scripts invoke Cargo, Contract and
the link generator. PORTING leaves these host files in place. No downstream
crate is available. These tests run natively through the adapter. The
portable vectors compare a smaller set of calls, including seeded inputs.
The gate also regenerates every vector through the integrated adapter.

Vendor contains the top-level plan K files and the values group. The
published arena-based plan value store has no Rust terminal Value ABI.
The local sequential wire format is a transient adapter transport.

The pinned compiler can import integer-only records. The private writer
has a boolean failure latch and crosses internal function boundaries.
The joined order keeps those calls private and avoids duplicate types.
A failed attempt publishes no output. See evidence.json for Lean totals
and benchmark samples in bench.csv. The speed data covers a single
operation, excludes setup and uses the joint process high-water mark.

The integrated library joins Markdown after the application to share the
base text symbols. The host decodes little-endian word offsets. The
additional vectors exercise block publication, key completion and
one-shot background wakeup. This does not establish race equivalence or
exhaust the disk error paths. Counters and session offsets are u32.

## Additional checks

The generated Rust oracle compares one million key files against the
unchanged private Rust parse function and one million redactions against
the original public scrub. It composes quote pairs, duplicate and empty
values, export prefixes, whitespace, controls and Unicode. No real key
material is used. K request tests exercise permission masks, cancellation,
bad input, error formatting and the publication boundary. All 40 faults
in the keys mutation sample were refused.

A separate compiled adapter copy can return early from each method in
oracle/early.tsv. Its inactive control must match every reference vector.
One return is activated per process. A changed vector or a failed Rust
assertion rejects the fault. The check records the individual outcomes.
This checks the listed entry points. Other adapter branches may still
escape. The generated inputs sample the named operations only.

## Archived replay

I ran the check on Linux x86-64 from a git archive with Rust 1.100.1
and Laser 2f0700f0. The standalone build passed with RUST_TREE unset.
I did not test a macOS host. The benchmark reports peak child RSS in
KiB, including any larger footprint before exec. It uses Python resource
usage and normalizes the macOS byte count.

The native comparison matched 1,000,000 key files and 1,000,000
redactions. The whitespace check matched all 1,112,064 Unicode scalars.
The guard tests exercise the maximum u32 count and its successor.
The check caught all 17 attempted early returns after the control
reproduced the reference. A separate generated C test unit recorded
entry into all 71 application functions. Entry counts cannot establish
that every branch ran.

The key-file generator mixes export prefixes, quoted values, empty
fields, controls and Unicode whitespace. The redaction comparison uses
the original Rust scrub function on the same strings.

## Results at the pin

At compiler 3214567e the three native arms and Wasm each passed
247 tests. All 18 seeded mutations failed parity. The
adapter matched 232 reference vectors, plus 27 `#adapter` lines that only
the adapter prints. All 21,497 adapter invocations in the probe were
answered by K. The main K unit has 653 sites approved by Lean and 346
residual sites (652 and 347 under 335a4d45, with the same source).
Including Markdown, the integrated library has 2509 approved sites and
2867 residual sites. This total includes the application.

The paired timings below were measured at compiler 2f0700f0 and were not
repeated in this round.

In pairs 1 through 9 the Rust median was 14,562 ns per batch
and the K median was 467,652 ns. The median paired K/Rust
ratio was 32.07, with observed range 31.64 to 202.63. The joint peak
was 10,752 KiB. Timings include FFI and shared-machine noise. This small
sample has no independent noise control or per-arm memory breakdown.
K was slower. Shipping Rust remains in place.

## Sampled mutations

The private boundary suite passed 9 more tests on all three native arms
and on Wasm. Its results are separate in evidence.json.

kmutate sampled every condition and arithmetic fault and 30 constants in
each of the 7 K files, seed 2. Of 1341 sampled changes, 1158 were
refused at once and 183 survived. None timed out. After the added
vectors and tests, 146 of the survivors are refused on recheck. The
other 37 preserve behavior for the reasons in mutation-survivors.tsv.
oracle/rechecked.tsv has each outcome. These are samples. They cannot
establish full branch coverage.
