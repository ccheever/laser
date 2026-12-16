# Count nonoverlapping aa

The first slice used base snapshot 002. The final gate uses 003 for UTF-8 and Unicode whitespace. Check the Rust
answer first, then time 10,000 calls per arm in alternating order. Pair zero
warms the code. Record elapsed nanoseconds and joint process peak RSS on Linux.
Storage is borrowed and the K function allocates no heap. This comparison
includes the ABI but excludes setup and cannot establish integrated parity.

## Reader

The vendored Markdown sources run in the same Lean-checked native library on
the integrated path. The adapter converts its word records to borrowed
source ranges, owned strings and table cells. K dispatches requests, filters
files, parses prefixes and headers, computes the ordered permutation, folds
fields, ranks hits, limits the index, recognizes blocks, builds marks,
outline records and links, and emits error pages. Binding loop limits before
a loop proved more reliable than reading a slice element in the range.

K now issues directory open, next, stat, read, close, publish and
discard requests. A read failure yields an empty body in a scan and
an error page on a direct read. Acquiring the cache before a failed
explicit read could leave a stale snapshot. A private test checks
the order, including cancellation. K writes the four-word sort rows
and selects cache hits and fallback probes for links.

The generated terminal interface stays in Rust. The adapter performs directory and file calls, normalizes path components,
retains scanned Entry storage, handles symlinks, assembles segment loans
and marshals plan values. K assigns cache slots by exact component bytes,
selects the current file and neighbors, and emits index and page records.
A linear cache costs more per lookup than Rust's hash table. The local wire and text helpers supply sequential Value
output, Unicode trimming and byte navigation. Plan files are vendored as
published. The table-cell interchange reserves NUL and LF delimiters.
The direct cases do not cover every Markdown or file error. The real
corpus passed all three VT tests, with no downstream crate for rung 3.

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

The projection vectors use Rust fields for individual page parts. The
native adapter replays the same full requests and checks the resulting
vectors. Fixtures cover missing and unreadable pages, the 120-item limit
and column padding. They do not prove all rich-text segment combinations.

## Markdown integration

After the dependency refresh, all three original reader tests failed
with ParseIntError InvalidDigit at the piece decoder. The new word stream
uses one minus sign for an absent source range. Consume that marker or
the two range words, then read the optional atom payload separately.
The original terminal tests exercise the absent-source path.

## Additional checks

The generated Rust oracle compares one million numeric prefix parses
and one million occurrence counts, including overflow and empty segments.
The corpus mutation run exposed gaps around invalid UTF-8, a nine-byte
filename, key prefixes, rank order, zero remaining credit and short credit.
These now have K tests. A forced match on a mismatch gives zero progress
in llp_count. A timeout in the mutation log is recorded separately from
a value rejection.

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

The native comparison matched 1,000,000 numeric prefixes and 1,000,000
occurrence counts. The whitespace check matched all 1,112,064 Unicode
scalars.
The guard tests exercise the maximum u32 count and its successor.
The check caught all 6 attempted early returns after the control
reproduced the reference. A separate generated C test unit recorded
entry into all 50 application functions. Entry counts cannot establish
that every branch ran.

The number generator includes digit runs spanning u32::MAX, repeated
dots, embedded NUL and non-ASCII input. The match counter also sees
empty needles and mixed case.

## Results at the pin

At compiler 3214567e the three native arms and Wasm each passed
439 tests. All 17 seeded mutations failed parity. The
adapter matched 429 reference vectors. All 255 adapter invocations in
the probe were answered by K. The main K unit has 426 sites approved by
Lean and 188 residual sites (422 and 192 under 335a4d45; the K source
did not change in this round). Including Markdown, the integrated
library has 2282 approved sites and 2709 residual sites. This total
includes the application.

The paired timings below were measured at compiler 2f0700f0 and were not
repeated in this round.

In pairs 1 through 9 the Rust median was 8,333,169 ns per batch
and the K median was 46,304,376 ns. The median paired K/Rust
ratio was 5.39, with observed range 4.58 to 19.56. The joint peak
was 10,752 KiB. Timings include FFI and shared-machine noise. This small
sample has no independent noise control or per-arm memory breakdown.
K was slower. Shipping Rust remains in place.

## Sampled mutations

The private boundary suite passed 6 more tests on all three native arms
and on Wasm. Its results are separate in evidence.json.

kmutate sampled every condition and arithmetic fault and 30 constants in
each of the 6 K files, seed 2. Of 886 sampled changes, 753 were
refused at once and 133 survived. None timed out. After the added
vectors and tests, 103 of the survivors are refused on recheck. The
other 30 preserve behavior for the reasons in mutation-survivors.tsv.
oracle/rechecked.tsv has each outcome. These are samples. They cannot
establish full branch coverage.
