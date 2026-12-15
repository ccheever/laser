# Ledger observations

The initial 53 names agreed under all three arms. The short scanner
validates the borrowed bytes using base 006. Rust already has a str. The
seven alternating pairs in bench.json timed 1,060,000 calls each with
an offset and length assertion per call. The first run took roughly 9 ms
in optimized Rust and 23 ms in K. Peak process RSS was 1,900,544 bytes
for each. The measurement includes the generated call boundary and
cannot isolate allocation or predict whole-map speed. Keep shipping Rust.

The v0 reader uses an arena of pending grammar operations. The original
uses recursion. Only a back-reference increments the depth counter.
A second arena keeps every root in parse order. The export groups the
spans by role for a direct comparison with the four Rust fields. The first
222 v0 cases and 53 root scans passed all three arms and Wasm. The tests
include all ASCII letters as tags and disambiguator digits, malformed
lengths, generic types, function signatures, constants and vendor suffixes.

Map and live readers deliberately differ at CRLF, headers and malformed
rows. The first normalizes lossy UTF-8 into local storage. The second
publishes offsets into the original bytes. Only diagnostics use a lossy
copy and a generated Debug escape table. The first ledger replay
passed 442 cases per arm including Wasm. The Rust harness ran the
19 original tests and two additional tests, with gate outputs reserved
for the next slice.

The forbidden reader keeps rule order for constant publication and
sentinels while sorting charged names by group and key. A Y path can
name a callable before its defining crate. Recording roles before
charging prevents double counting. All 500 replays, including the
19 tests' captured calls and all four projections of a Forbidden
value, passed on the three native arms and Wasm.

The filesystem simulation follows the replay convention of the filesystem
port. The Rust reference uses std::fs directly. Its iterator, metadata and
read calls remain primitives in the shim. K consumes completions and emits
one pending request at a time. It closes all outstanding directories after
a failed nested stat. Replaying the history repeats K parsing and may be
expensive on large bundles. The 552 replays passed in all four executions.
The first optimized generated comparison agreed for a million inputs per
operation. The original crate and its overlay need separate Cargo output
directories: alternating them in parallel lost an exact_svg_parse rlib.

Safety checks and reachability

The first v0 mutant removed the back-reference guard. It exhausted
memory on a cycle before the sanitizer run could report a useful
mismatch. I stopped that child by PID and moved the mutation runner to
Wasm with a 256-page memory limit and a four-second execution timeout.
A forward reference to a valid later root now kills this fault by value.
The 63, 64 and 65 edge cases separate the depth boundary. A refused
arena push now has its own v0 status, distinct from malformed grammar.

The allocation and wire probes exercise a one-byte output arena,
a bounded parser stack, insufficient object storage, malformed lengths,
invalid UTF-8, a truncated completion and changed identity fields.
For every nonempty vector result the test first lends one byte too few,
checks the exact negative length and the original contents, then retries.
The two equivalent faults are listed in mutation-survivors.tsv. The sweep
samples sites and does not constitute exhaustive mutation coverage.

An attempted raw byte filename failed on APFS with os error 92,
"Illegal byte sequence". The probe compares the rejected read with Rust
on that volume and uses a valid accented resource. Volumes supporting
the name exercise actual non-UTF-8 resource display. Input maps cover
invalid UTF-8 on either host. The Debug escape table comes from the
pinned toolchain and is regenerated and compared at every scalar.

## Results and limits

The final source includes the complete grammar, group classification,
live spans, sorted charge and ledger rows, diagnostics, host continuations
and rendering. The original sources remain the oracle. The two direct
base dependencies are text and radix from snapshot 006. Local helpers
replace Rust line splitting, lossy decoding over base_scalar, integer
radix accumulation, ordered insertion, Debug formatting, Unix path
comparison and the continuation stack. There is no missing Exact3
library dependency. The Product caller supplies its bundle path.

The latest seven pairs in bench.json have median times of 10.397 ms
for Rust and 28.407 ms for K per 1,060,000 calls. The median paired
ratio is 2.775. Both processes reported 1,900,544 bytes peak RSS.
This short, shared-machine benchmark is noisy and measures the scanner
only. It gives no basis for a replacement or an integrated speed claim.

Two lessons from the trial concern ownership. The private parse stack
makes the depth limit specific to references while allowing ordinary
nesting to consume dynamic memory. Recording all roots separately from
the charge also permits exact differential checks of the ignored
instantiating crate. Scratch assembly of the full group graph first
failed with "mixed indentation" at line 3029 in base_rotr32. Normalizing
leading pairs of spaces in the joined string let all 104 sources build
without changing any vendored dependency.

The wider library's proxy test failed because the Swift source count is
23,066 against 23,000. This happened with and without the adapter. A
different test explicitly attempts termination of PID 1 and is excluded
from both runs under the lane's process rule. The unmodified tests for the
assigned files ran in full. The dependent's success establishes that it
still builds and passes with the replacement installed. Its tests do not
establish call coverage for all ledger entries. The bypass probes check
that separately. No crate-wide rung 3 or independent review is claimed.
