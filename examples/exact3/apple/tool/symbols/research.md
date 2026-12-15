# Ledger observations

The initial 53 names agreed under all three arms. The short scanner
validates the borrowed bytes using base 006. Rust already has a str. The
original seven alternating pairs timed 1,060,000 calls each with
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

With the extra negative prefix case the seven pairs in bench.json cover
1,080,000 calls each. Median time was 12.098 ms for Rust and 38.196 ms
for K. The median paired ratio was 3.177. Median peak process RSS was
1,900,544 bytes for each.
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


## Compiler update 4 audit

The three dynamic needle comparisons now use base_compare on bounded
slices. The two remaining eq_at calls have literal needles. Prefix,
suffix and equality tests use windows with a different last byte, short
inputs and empty slices. The first test spelling called tail directly
on a literal and got LSR0107. Binding the bytes before taking the view
worked. Replay now checks each output byte without the production
comparison helper. Production Lean approvals rose from 583 to 586 and
residual sites fell from 342 to 338. The combined scan found no duplicate
declarations. No floats, signed 64-bit slices or large local arrays are
needed. The largest production fixed array is 20 bytes.

The first new names sweep let the removal of the v0 prefix guard through.
Rust returned no root for __XC3std and the committed case now rejects
that mutation. The next sweep accepted an ignored byte push failure.
The new one-byte arena probe checks the exact fill and the next write,
including a failed write in the middle of a single append. Both faults
also run as directed mutations. The Unicode range table offers no
automatic mutation sites. A directed change to the start of the range
containing U+0301 now checks the table against the Rust diagnostic.

The generator records a separate counter for every comparison. In addition
to the 14 earlier operations, it drives both file APIs over real fixtures
and checks the original crate's results and errors. Generated output
storage is sized to the reference answer. The file cases use a second
seed, preserving the original map and symbol sequence. A clean archive
with only the shared types supplied beside the group passed the native
replay with RUST_TREE pointing to an absent directory.

## Recorded ledger validation

A caller of the byte interface can supply a truncated or invalid trailing
row even though Rust's BTreeMap cannot represent one. An empty measured
ledger skipped that row entirely. The new recorded-tail test failed in
Wasm before the change with `Error: laser_test_at_symbols_recorded_tail`.
One K reader now checks the key, UTF-8, value and strict ordering of every
row. It retains the current key across ceiling lookups and drains unmatched
rows before publication. The malformed-input probes keep a canary in the
destination. The initial replay after this change passed 573 checks on
each native arm and Wasm. The production build retained 342 runtime checks,
four more than before.

The first sweep of the revised ledger reported two unexpected survivors.
Line 47 returned true on a failed key append. Line 137 returned true
when writing the ceiling number failed. Neither fault is equivalent.
A one-byte key arena now covers a failed insertion and a successful edit
of the previous key. A separate one-byte row arena checks the next
allocation. For each ceiling diagnostic, a budget probe checks every
short capacity up to the exact fit. These probe the private arena, where
failure differs from an undersized public destination.

## Independent review follow-up

The review confirmed the two source files and the replayed tests at rung 2.
It found that the earlier corpus accepted checked addition in the live
sum and byte-based padding in the table. Both operations were correct
in the original K. The Rust ledger oracle now uses release arithmetic.
The new corpus includes u64::MAX plus zero, one and two, along with
caller-built reports. Generating reports only from live links would
restrict names to the ASCII rule table. See AUDIT-RESPONSE.md for the
observed failures. The three native arms and Wasm passed 605 vectors
and 15 private tests each.

The fresh seven-pair benchmark in bench.json measured 1,080,000
crate-root scans per sample. Median times were 13.719 ms in Rust and
44.360 ms in K. The median of paired K/Rust ratios was 3.208. Median
peak process RSS was 2,113,536 bytes for both. These shared-host samples
include variable contention. They establish a baseline for the scanner
only. Keep the Rust implementation in production.

The interface uses u32 spans. A frame exceeding that range or a staging
allocation failure is outside the adapter's representable result space
and may panic at the Rust boundary. Sorted insertion can take quadratic
time for reverse-ordered distinct keys. A large production map has not
been benchmarked. These limits and the source ceiling prevent a shipping
recommendation.

## Integration rerun

The original library passed 422 and failed two. The K overlay passed
423 and failed one. Both runs exceeded the Swift source ceiling by
66 lines. The unmodified library also returned the wrong launch
refusal in the held console case. The launch test passed when repeated
alone in each binary, and in the full K run. Its two-second deadline
makes contention one possible cause. The failure log in integration.json
remains the authority. The original ledger module passed all 19 tests.
The four additional consumers passed 12 with 9 ignored. The dependent
exact-macos passed 128 with 77 ignored.

The first default check reached the evidence join before integration
finished. It stopped with `RuntimeError: stale evidence integration.json`
after rejecting all 42 directed faults. The separate stages must have
the same source identity. The default check now marks summaries that
came from a separate invocation.
