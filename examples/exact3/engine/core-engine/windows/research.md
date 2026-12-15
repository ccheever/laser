# Windows experiments

[observed] The first check compiles the unmodified WindowWaker section from
app.rs with rustc -O to access its atomic in both benchmark arms. The test
records wake counts and closed state through two closes. One inverted
dispatch mutation fails. See evidence.json and oracle/bench.txt. Both
timed loops reuse two Arc instances, with no per-probe allocation. K passes
one u8 and returns a bool through the native ABI. The samples on this
shared machine are noisy. No parity or integrated performance claim.
The registry, retention and teardown are outside this first probe.

[observed] On the first widened run 37 of 38 passed. The refusal test
used a registry loan as decode scratch and reused it after an error.
That invalidated the registry count. Keeping a disjoint scratch loan
fixes the test. The next joined run passed 39/39 including the original
wake trace, with the same results under Wasm. The registry allocates
ordered triples and compacts a contiguous target pool. K assigns and
recycles callback slots. This makes lookup deterministic and keeps
empty strings distinct from missing targets. Insertion scans for an
unused slot and can be quadratic. No performance comparison for large
registries. The codec normalizes repeated parameter keys with sorted
insertion. Refused writes never publish scratch.

[observed] The base 004 text and checksum files were copied unchanged.
The codec uses base_validate and base_compare. The digest uses
base_fnv64 for plan strings. The registry and codec use independent
fixed-width loans for portable Wasm builds, following the reserve-before-
publication pattern from directory and layout_graph. No code is copied
from those examples. The route snapshot supplied project and validate
through its portable request interface. The join rewrites three loop
guards in scratch as documented in BLOCKERS.md.

[observed] bounds.lsrk implements the two scalar admission checks from
exact_core::layout_seam::Constraints::from_points locally. Only whether
the conversion succeeds is needed. The rounded result is discarded by
app.rs. No corresponding routine was present in the core K snapshot.
The queue, reply rotation, route entity key, guard evaluation, local
reset and restored session commit still require their respective Rust
engine or session owners. The port does not count any of those bodies.

[observed] An empty target needs a distinct representation even with
4,294,967,295 bytes already in use. Refusing an empty append in that
case could cause the host to retry with the same allocation. The K span
constructor now uses offset one for every empty target. A direct check
covers the full-pool arithmetic and the last nonempty one-byte span.
The test exercises offsets without allocating a four-gigabyte buffer.

## Integration

[observed] A scratch Cargo overlay replaces the whole app module and
preserves every Rust case. A binding crate isolates generated unsafe FFI
from the engine's unsafe-code prohibition. The unmodified test binary
exercised all eight cases, including a callback that re-enters target
lookup and one whose capture must survive simultaneous unregister. The
first worker run passed 41 tests. The full crate and stock contract
binary reported the same E0063 at core-link/tests/fixtures/body.expr.
No fixture regeneration or replacement is used.

[observed] The engine harness also extracts every raw application fixture
and the host implementation from multi_window_1212, compiles each plan,
and records the live digest. It exports the guarded route before and after
a sibling fence, tests restore refusals in precedence order, and samples
the public fold and modal APIs. The per-field K tests check exact bits
and counts. They cannot establish atomic ordering or the rest of a scene.
The unmodified integration tests supply that additional evidence for the
paths they exercise.

[inferred] The typed record importer does not remove this join. Native
and Wasm share the same joined implementation. The portable C ABI uses
disjoint scalar slices. The user-visible Ce records are the engine's
descriptors, while offsets, lengths and the current cursor stay private
to this implementation. Record imports alone would leave the text and
callback ownership questions unchanged.

## Failure, mutations and cost

[observed] The 30 directed K mutations each failed an executed value test.
The separate kmutate sample uses seed 1212 and up to 40 sites per file.
The first sample allowed a changed closed byte because it still represented
true. The private test now requires the canonical byte. A subsequent sample
missed short fence copy storage and needless growth at exact capacity. New
refusal tests catch both. Resampling after the empty span fix found two
more missed checks. The registry test now updates an empty loan and
looks up a live target with no space for the result before retrying.
The 40-site pass additionally exposed missing tests for pool compaction
with out-of-order slots, empty final parameters, and unused input words.
The final sample rejected 244 out of 246 changes.
The remaining two are described in mutation-survivors.tsv. This is a sample
of a much larger mutation space. No exhaustive claim follows.

[observed] In oracle/bench.txt the median per 500,000 probes was about
0.579 ms in optimized Rust and 2.373 ms through the optimized K ABI.
The combined process peak reported by wait4 was 21,848 KiB on Linux.
This includes launcher overhead and cannot distinguish arm-specific
memory. No inner-loop allocations are needed. There are two shared
callback handles and one byte per closed flag. Scheduling variation was
large enough to reverse several pairs. Retain shipping Rust. No claim
about integrated latency follows from an atomic state probe.

[observed] The native and Wasm windows implementations each had 245 of
461 sites approved with 216 runtime checks remaining. The separate
native route join had 1,643 approved and 253 residual sites. Lean checks
selected obligations. It provides no proof that Rust lease retention,
the JSON handoff or the wake schedule is correct. The portable codec
uses u32-addressable loans and matches the native Rust error convention
for a length exceeding the remaining input. A native-width overflow of
usize on a 32-bit Rust host was not exercised.

[observed] Linking the same Rust harness to the K-backed engine produced
372 identical TSV records, including the exact callback ID order. This
extra comparison tests conversion and execution on both sides of the
ABI. The full engine fixture failure is independent of these records.

## Shared production build

[observed] At d45a2a5d3 the lead's oracle/combined.py assembles the
landed sources by group. Its base 002 text file is a byte prefix of the
standalone 004 copy. The shared join uses 002 once for base_validate
and base_compare, then the local checksum and seven window modules.
The separate route library remains outside that join. For paint,
windows and engine, laser verify --lean approved 835 sites out of
1,473 on native64 and wasm32. The native64 build of all landed groups
had 99 entry diagnostics and failed five native tab cutpoints. Repeating
the join without windows yielded the same message multiset and five
names. NOTES.md records the dependency issue for the lead.

[observed] Cargo's contract compilation failure masks another dependency
in the independent oracle target. The four tests that build the Lean
semantics reference fail before comparison. The host lacks lake both
on PATH and in the elan fallback. A stock --test oracle run returned
the same four failures among fourteen tests. The K checker uses the
separate pinned Laser Lean executable.

## Compiler and ownership follow-up

[observed] The silent finding in the engine belongs to paint/inset.
The landed lead version already binds its threshold to an f32 local.
Windows binds its f32 scale and zero locally. The modal conversion
explicitly widens to f64 before multiplying. The corpus now contains
all three positions around the hinge boundary and a lookup of y when
only x matches the length. The dynamic eq_at call uses a length check
and an offset from the private pool. The new compiler compares actual
bytes. The joins have no duplicate declarations, unresolved calls,
Slice[i64], exported arenas or large Wasm frames. The driver checks
declaration uniqueness and fixed array sizes before compiling a join.

[observed] The old adapter scheduled host actions after reading a K
mask. The new adapter executes one K request at a time. A fresh epoch
distinguishes a reentrant invocation from its caller. K rejects a
stale epoch, serial, operation or callback handle without consuming the
current request. Only one capacity retry is possible. The register
and unregister jobs exchange exactly one lease at the assigned index
and close a previous occupant while locked. A broadcast unlocks the
fence before locking the registry, retains the chosen siblings and
unlocks before sampling or invoking any callback. The retained handle
is dropped after each attempted wake, including a skipped closed wake.
On ordinary failure the first error survives cleanup. The Rust driver
provides the atomic operations, native guards, leases and actual
callback. Rust unwinding releases resources if a callback panics.
The protocol tests use completion failures and do not simulate unwinding.

[observed] The same driver performs attachment, drain, modal commit,
intent transfer, session reset and restore. K requests the next effect
only after consuming the current response. Typed engine operations are
the external dependencies of the original file. No Rust implementation
of app.rs is linked into the adapter run. Completion refers to ownership
of this file within the engine, and does not imply the full engine has
been replaced. The host AppKit and native guard configurations remain
untested as native binaries on Linux.

[observed] When a changed binding crate reused a Cargo output location
the compiler reported missing ce_windows_begin and ce_windows_complete
despite the new generated bindings. The overlay now derives its local
package version from its two archives, bindings, operation declarations
and adapter. The harness uses compiler-artifact and build-script-executed
messages from the selected Cargo invocation and takes the compiler pin
from K_PIN. A standalone checkout needs no lane directory.

[observed] One seeded change from lo<hi to lo<=hi loops on the last
element. Both native arms required termination in the exploratory pass.
The mutation command now applies a CPU limit to each child. Kmutate
reports a refusal if a changed program fails its command, including
a trap, build error, fuel exhaustion or CPU limit. The independent
directed faults require an actual failing value test. A short buffer
with a declared ten million parameter pairs catches loss of the
early refusal in the encoder. Pilot exhausts fuel on that mutant.
The unchanged implementation returns at the missing first key.

## Previous run on 378c10b8

[observed] One full check.sh invocation rebuilt both targets, reran the
stock reference, applied every directed fault and sampled mutation,
replaced app.rs in scratch and ran the unchanged tests. It wrote
evidence.json and exited 1. All 117 tests passed on each native arm
and Wasm, including 46 protocol tests. The worker passed 41 tests.
Stock and the K-backed engine each passed all eight assigned cases.
The contract target could not compile. The library plus all 19 other
integration targets reported 244 passes including the eight, four
missing-Lake failures and six ignored cases. The doc target ran zero
tests. The four failing test names and diagnostics match the separate
stock oracle run. The 742 source lines are complete in this group and
the 1,181 test lines replayed. Both rows remain at rung 2.

## Independent audit follow-up on 2f0700f0

### F1 growth measurements

[observed] The workloads are the reviewer's ascending registration
sequence with session IDs 1 through N and target "win", and a single
EXNV entry with N reverse-ordered parameter keys of the form k00001
and value "v". Each decode must produce the exact stock re-encoding.
The timing statistic below is the median elapsed milliseconds over
three runs. [Raw samples](oracle/scale.txt) contain three passes with
the old K and three with the new K, each paired with the Rust control.
The old joined source hashes to the windows.lsrk value in the evidence
at caa600d2a. Both K libraries were built with 2f0700f0, Lean and
release optimization. The probe compiles the unmodified ExactApp and
NavSnapshot definitions from app.rs up to the CoreEngine impls with
rustc 1.100.1 -O using dependencies from the Cargo test profile.

| Workload | N | Rust before | K before | Rust after | K after |
| --- | ---: | ---: | ---: | ---: | ---: |
| Register | 200 | 0.0281 | 1.3204 | 0.0284 | 0.0282 |
| Register | 500 | 0.0423 | 18.8195 | 0.0596 | 0.0705 |
| Register | 1,000 | 0.0798 | 153.6946 | 0.1206 | 0.1537 |
| Register | 2,000 | 0.1669 | 1,096.6845 | 0.2356 | 0.3583 |
| Decode | 1,000 | 0.2781 | 1.2806 | 0.4861 | 0.2145 |
| Decode | 2,000 | 1.0903 | 4.6122 | 1.7667 | 0.4892 |
| Decode | 4,000 | 3.9914 | 17.3385 | 6.3273 | 1.1058 |
| Decode | 8,000 | 14.7285 | 76.8313 | 23.5986 | 2.3612 |

[observed] Reproduce with CE_WINDOWS_TMP pointing at the check output,
RUST_TREE set and `python3 -B oracle/measure.py`. An optional argument
selects another directory containing windows.rs and libwindows.a.
The standard check also runs scale.rs against the actual stock Cargo
artifacts and prints one pass. Its stock engine uses the test profile.

[limits] This is an algorithm growth probe. The Rust control times the
public calls including allocation and synchronization. The K timer
includes the ABI call on already loaned storage. The registration loan
at 2,000 contains 6,001 u64 cells and 6,000 bytes. The parameter sort
needs no additional array beyond the decoded words. Callbacks, directory
allocation and the host protocol are outside those K timings. Shared
host load moved the Rust control substantially across runs. These
measurements support the change in growth and establish no integrated
speed or memory parity.

[inferred] The previous fresh insertion searched for each unused slot
across the live set. K now allocates the next dense slot and merges
equal-sized runs. Each slot moves at most once per level. Finding a
session searches at most log2(N)+1 sorted runs, giving O(log² N) search
and O(N log² N) worst-case total fresh insertions. This also avoids
reverse-order shifts. Target replacement and removal can still move
linear amounts of data within a page. Collection merges runs before
filtering by origin and closure. Parameter heapsort uses original byte
offset as a tie breaker and compacts equal keys in one pass. It uses
O(N log N) comparisons even on reverse input. The segmented transfer
uses stable merge passes with the same last-value rule.

### Audit regressions

[observed] Before refreshing the route copy, both new restored-route
vectors failed. The fallback returned a declared-route mismatch. The
normalized dot segment incorrectly succeeded. The refreshed archive
and stock validate_restored agree on both inputs.

[observed] Small-window testing exposed a separate segmented digest
error. The initial adapter forwarded the four leading plan counts as
consecutive fields. The first differing reference record was index 2.
The adapter now lends the section count on K request and keeps a
separate cursor for payload words. A second 16-byte run matched all 372
records and passed the eight unmodified multi-window tests.

[observed] The new mutation sample exposed missing empty-array,
first-insert, short-write and run-boundary cases. The two less-than
operators on registry line 146 were isolated individually. Allowing the
index to cross a run failed two value tests. Equality of the session key
is possible only when reading the last slot itself. The trace records
that second change as equivalent. See mutation-survivors.tsv for all
four explanations.

[observed] The lead's combined.assemble consumed the group manifest
and included all eight local modules. Both native64 and wasm32 passed
Lean verification with 9,007 of 16,879 sites approved per target.
The earlier shared-join errors and the invariant rewrite are obsolete.
The Linux run uses the K driver for the app public API. AppKit and
native back-guard decisions have portable K tests only.

### Supplemental native probes

[observed] Running `python3 -B oracle/probes/run.py` linked the same
programs against the two actual Cargo artifact sets from check.sh.
The churn seed 0x123456789abcdef drove 20,000 session changes,
lookups and broadcasts across dense and distant IDs. Both 20,001-line
outputs including the final closed flags hashed to
d0ae8c6b1cec2c951c56a297984211b8841e9311eb047c891a2a9d7b44251c47.

[observed] The Linux x86-64 length probe maps a sparse anonymous
region, writes EXNV on the first page, and borrows three prefixes.
The first 40 bytes form a valid empty snapshot. Both engines accepted
it and returned "trailing bytes in nav snapshot" for lengths 4,294,967,296
and 4,294,967,336. Narrowing the latter to u32 before decode would
incorrectly accept the short prefix. This tests actual slice lengths
without allocating physical storage for the entire region.

### Full run and limitations

[observed] The full audit rerun on 2f0700f0 wrote evidence.json and
exited 1. Both native64 and wasm32 verified with 354 of 708 sites
approved. The separate route build had 1,695 approved and 276
residual. All 144 replay tests passed on each arm and on Wasm, including
49 effect traces. The check refused all 38 directed faults. The sampled
trace matched the committed 286 rows with 282 refusals and four
equivalents. The generated corpus matched on both transfer formats.

[observed] The negative control had eight passes, 372 matching records
and zero K returns. The new check rejected it. The real adapter had
36 distinct K returns in the assigned tests and 39 in the reference
program. With 16-byte thresholds those counts were 40 and 45.
Both variants passed all eight and matched all 372 records.
The worker passed 41. The library plus 19 non-contract test targets
had 244 passes including the eight, six ignored and four failures.
The four failure names and diagnostics matched the stock oracle run.
The doc target completed with zero tests. Both contract attempts
reported E0063 for the missing clipboard field in the Links fixture.
No rung 3 or shipping performance claim follows.
