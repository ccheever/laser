# Port study

See [the audit response](AUDIT-RESPONSE.md) and the final section for
the current implementation. Earlier measurements and samples below
refer to the snapshots at c40c82a9d and its predecessors.

## Earlier checkpoints

The first differential runs Rust-generated tests on Pilot and both native
builds, then checks each export on Wasm. A single mutation checks the
initial slice. See evidence.json for counts. The oracle builds in scratch
under the original manifest. This first pass has no integrated evidence
or timing claim. The Wasm linker needed a local versioned name.

The second differential replays 120 provider requests in 16 traces plus
nine challenge vectors. It imports the original private protocol and wire
files in a Rust example, harvesting constants and callback lists from the
test suite. Random outputs are consistently renamed to deterministic
base64url strings before replay. K decodes the form, checks the callback
and challenge, spends grants, tracks expiry and emits chooser, redirect,
JSON and journal rows. The sorted packed arena makes insertions and
removals linear. Pruning inspects at most eight deadlines but may move
the full suffix. No claim of map or tree complexity parity.

Eleven traces initially failed because eq_at with a variable operand
compiled as a zero-length match. Using base_compare restored all cases.
Wasm reported "RuntimeError: memory access out of bounds" on the default
stack. A 1 MiB linker stack accommodates the same corpus, including
the full 16 KiB form workspace. Seven seeded changes failed. This
checkpoint covers protocol behavior before the loopback adapter.

## HTTP and loopback integration

The initial integrated oracle compared 161 provider requests in 21 traces, nine PKCE
cases, 12 request reads, four response writes and eight command-line cases.
The expanded callback set covers encoded dot segments, opaque paths,
embedded IPv4, IPv6 compression, empty authorities, Unicode and ports.
Original wire functions read and write over loopback. The seven invalid
argument cases invoke the original binary. The valid switch mapping is
harvested from its source. Four additional K tests check hold order,
shutdown, the pruning budget and refusal before mutation. A first
argument extractor panicked with `called Option::unwrap() on a None value`
while locating fault fields. It now reads the FaultConfig declaration.
The initial release-counter mutant survived with `"passed":2,"failed":0`.
The hold test now checks the next epoch after release.

The host shim performs socket I/O, entropy, time, locks, thread scheduling
and destruction. K decides what to read or write, when to park a response,
and the order of wake and join operations. Fault strings are borrowed.
The shim holds the current Rust fault record under a mutex. Private unit
tests additionally project K rows back into their original test shapes.
The integration runner links the K archive into the test provider and
uses the OAuth crate as a real dev-dependent. The differential harness
uses deterministic substitutes for random opaque identifiers. It does
not measure entropy quality or compare thread schedules.

The local helpers in bytes, fields, redirect, wire and store implement
form decoding, callback parsing, HTTP framing and deadline storage.
Base 002 supplies UTF-8, number, JSON, digest and codec primitives.
The comparison covers this fixture's protocol. General URL and HTTP
parser conformance, Unicode whitespace around headers, very large TTLs,
allocator failures and arbitrary scheduler races remain unproven.
Nanosecond deadlines saturate. Time is sampled once per decision and
entropy once per request. Very large configurations and histories must
fit in u32-indexed loans. The host obtains fresh output and scratch
vectors for each response. Copying and linear arena compaction could
dominate larger workloads. Keep the shipping Rust implementation.

An intermediate Lean check reported `auth.function 101 failed Lean
cutpoint check` plus three callers, even though all 58 tests passed.
The backward UTF-8 search now visits at most three continuation bytes.
A smaller reproducer and the exact compiler errors are in the lane's
BLOCKERS.md. The stack change above is needed on Wasm only.

The first integrated run passed 58 cases on the three arms and
on Wasm, with all 16 mutations rejected. Lean approved 1,041 sites and
left 903 checks in place. All 15 original provider tests passed, including
three private unit tests and 12 loopback cases. The OAuth dev-dependent
passed 109 tests. No tests were ignored in those two packages.

## Baseline

The first timing run covered 20,000 challenges per side with
output allocation and equality included. Rust took 1.41–1.59 ms and K
3.90–4.00 ms. K lost all eight pairs. Peak RSS was 2,272 KiB for the
joint process. This isolates one algorithm. It gives no estimate of
integrated request latency, thread overhead or separate heap use.

## Pre-audit rerun

The original suite passed under the updated compiler and Rust 1.100.1.
The expanded Rust harness now covers 195 requests across 23 traces and
25 wire reads. It compares malformed forms before custom faults, denial
before unknown accounts, chosen error bodies and redirects, failed
refreshes followed by retry, and additional callback boundaries. Unicode
spaces in content lengths and media types use the same trimming rule as
Rust. Truncating a status at three bytes can panic in Rust. The K result
-3 requests that panic from the adapter before publication. A leading
plus in a three-byte decimal status is accepted. The integrated command
line now runs the adapter binary through launch and error handling.

Additional K cases check invalid UTF-8, clock and decimal boundaries,
grant order independent of key order, one-byte reads, invalid method
delimiters, issuer limits, release state, missing entropy and short-loan
precedence. They retain the earlier refusal and epoch assertions. The
test-only Lean cutpoint failures for functions 192 and 198 were resolved
by separating concerns and making three seed inserts explicit. The old
header parser used ASCII whitespace only. The new Rust vector for
nonbreaking spaces and an ideographic space around +3 checks that fix.

The initial 35-second kmutate timeout for fields.lsrk line 26 came from
forcing the break condition to false. For a truncated multibyte suffix,
base_scalar returns a replacement with zero consumed bytes. Without
that break the loop never advances. The malformed suffix in
test_id_field_bounds reproduces this. This timeout is counted separately.

The sample contains 360 changes in nine files.
Of those, 339 failed immediately and 11 failed on individual replay
after adding tests. Nine preserve behavior for the reasons in
[the equivalence table](mutation-survivors.tsv). The remaining change
timed out as described above. The final comparison in each trace now
reads the whole served journal and compares it with the Rust bytes.
Forcing the second grant removal in protocol.lsrk line 207 can discard
a different row after a code has already been spent. The previous
response and count checks missed this. The journal caught it in case 38.

The [archived run](evidence.json) passed 69 generated and 30 private
cases on native O3, native ASan/UBSan, Pilot and Wasm. All 16 fixed
seeds failed. Lean approved 1,048 sites and left 908 residual checks.
The K-backed executable passed six CLI checks. The provider passed
all three private tests and 12 integration tests. OAuth passed 109
tests. Neither Rust package ignored a test.

## Pre-audit benchmark

Eight pairs of 20,000 PKCE challenges per side
gave a Rust median of 9.41 ms (2.98–14.99) and a K median of
29.25 ms (17.94–51.88). K won 0 pairs. The paired child process
peaked at 26,712 KiB RSS according to wait4. This number can include
the process launch footprint. It cannot distinguish implementations.
Other jobs were running on this machine. These samples replace the
earlier timing file and do not establish integrated performance parity.

## Independent audit follow-up

The Rust comparison now includes 19 host spellings crossed with six
path, query and port cases. The original trailing-dot redirect returns
302 and the Location bytes match. The private cases read both grants
one tick before, at and one tick after the deadline. The overflow
probe led to a host check for representable clock values. The
[audit response](AUDIT-RESPONSE.md) details the 64-bit observation
window and the Rust operations remaining in the partial host row.

The [archived run](evidence.json) covers 341 requests in 46 traces.
All 92 generated and 44 private cases passed on native O3, native
ASan/UBSan, Pilot and Wasm. Lean approved 1,066 sites and retained
911 checks. All 16 fixed mutations failed, including the loopback
comparison moved to the new host parser. The second mutation sample
is recorded separately in [oracle/kmutate.tsv](oracle/kmutate.tsv).
Six CLI checks, 15 provider tests and 109 OAuth tests passed.

Eight [pairs of 20,000 PKCE challenges](oracle/bench.csv) gave
medians of 2.40 ms for Rust and 8.21 ms for K. K won 0 of eight pairs.
The paired process peaked at 30,144 KiB RSS including launch overhead.
The benchmark measures challenge generation in isolation.

## Third audit round (compilers 91ed8193 and 3214567e)

K now follows the url crate on `..` after a drive segment at any depth
and on empty userinfo. It answers direct targets above the 16384-byte
wire limit with arena workspaces up to 1,431,655,765 bytes. Allocation
failure returns -5, which the adapter turns into Rust's abort. Each
rule has Rust traces (46 to 69) and the socket comparison sends the
auditor's URIs to both binaries.

The last [run](evidence.json) on 3214567e passed 173 cases (118
generated, 55 private) on the three test arms and Wasm. Lean approved
1,230 sites and kept 997 checks. All 17 fixed mutations failed. The
differential ran 1.1 million provider requests, HTTP heads and
argument lists each with no difference. 6 CLI cases, 7 socket cases
and 15 crate tests passed. The check still exits 1 in the dependent
OAuth suite. Its timed lease tests fail on this host for the
unmodified Rust as well, because fsync takes seconds to minutes here.
The [audit response](AUDIT-RESPONSE.md) gives the paired runs and the
77 of 78 remaining session tests that pass with K.

kmutate covered all nine K files (1,229 distinct mutants). New tests
pin the CLI fault bits, the configuration bound, held-row ordering,
the 0x80 status byte, loan sizes, the high-water mark and the
maintenance scan. 33 survivors remain, each with a reason in
mutation-survivors.tsv.

Eight [pairs of 20,000 PKCE challenges](oracle/bench.csv) on 3214567e
gave medians of 2.04 ms for Rust (2.02 to 5.05) and 10.96 ms for K
(8.64 to 13.77). K won 0 of 8 pairs and the median ratio is 4.92. Peak
RSS of the paired child was 32,992 KiB including launch overhead.
Rust stays the faster path, and no replacement is proposed.
