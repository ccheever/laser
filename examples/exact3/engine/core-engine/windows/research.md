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

[observed] The 24 directed K mutations each failed an executed value test.
The separate kmutate sample uses seed 1212 and up to eight sites per file.
The first sample allowed a changed closed byte because it still represented
true. The private test now requires the canonical byte. A subsequent sample
missed short fence copy storage and needless growth at exact capacity. New
refusal tests catch both. Resampling after the empty span fix found two
more missed checks. The registry test now updates an empty loan and
looks up a live target with no space for the result before retrying. The final sample rejected 44 out of 46 changes.
The remaining two are described in mutation-survivors.tsv. This is a sample
of a much larger mutation space. No exhaustive claim follows.

[observed] In oracle/bench.txt the median per 500,000 probes was about
0.659 ms in optimized Rust and 2.868 ms through the optimized K ABI.
The combined process peak reported by wait4 was 21,448 KiB on Linux.
This includes launcher overhead and cannot distinguish arm-specific
memory. No inner-loop allocations are needed. There are two shared
callback handles and one byte per closed flag. Scheduling variation was
large enough to reverse several pairs. Retain shipping Rust. No claim
about integrated latency follows from an atomic state probe.

[observed] The native and Wasm windows implementations each had 196 of
381 sites approved with 185 runtime checks remaining. The separate
native route join had 1,643 approved and 253 residual sites. Lean checks
selected obligations. It provides no proof that Rust lease retention,
the JSON handoff or the wake schedule is correct. The portable codec
uses u32-addressable loans and matches the native Rust error convention
for a length exceeding the remaining input. A native-width overflow of
usize on a 32-bit Rust host was not exercised.

[observed] Linking the same Rust harness to the K-backed engine produced
357 identical TSV records, including the exact callback ID order. This
extra comparison tests conversion and execution on both sides of the
ABI. The full engine fixture failure is independent of these records.

## Shared production build

[observed] At 95645d51d the lead's oracle/combined.py assembles the
landed sources by group. Its base 002 text file is a byte prefix of the
standalone 004 copy. The shared join uses 002 once for base_validate
and base_compare, then the local checksum and six window modules.
The separate route library remains outside that join. For paint,
windows and engine, laser verify --lean approved 786 sites out of
1,393 on native64 and wasm32. The native64 build of all landed groups
had 130 entry diagnostics and failed five native tab cutpoints. Repeating
the join without windows yielded the same message multiset and five
names. NOTES.md records the dependency issue for the lead.

[observed] Cargo's contract compilation failure masks another dependency
in the independent oracle target. The four tests that build the Lean
semantics reference fail before comparison. The host lacks lake both
on PATH and in the elan fallback. A stock --test oracle run returned
the same four failures among fourteen tests. The K checker uses the
separate pinned Laser Lean executable.

## Final counts

[observed] The final implementation passed 66 of 66 tests in each
native arm and in WebAssembly. The stock and K-backed Rust runs both
passed eight multi-window tests. The worker passed 41. After the
contract fixture prevented a full engine build, the library plus all
19 other integration targets reported 244 passes (including the eight),
four missing-Lake failures and six ignored tests. The doc target ran
zero tests. Rung 3 remains false. The 742 source lines stay partial at
rung 2. The 1,181 test lines are replayed at rung 2.

[observed] The stock oracle diagnostic and the replay extended with
two additional short-loan assertions ran separately while the long
Cargo run was in progress. The evidence uses those results and the
full check's logs. The joined K implementation was byte-identical.
The current check.sh includes both checks and exits nonzero on these
gate failures. No test, feature setting or fixture was changed to
avoid either failure.
