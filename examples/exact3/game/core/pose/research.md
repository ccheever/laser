# Pose experiment

This study covers the two pose source files and their three test files.
The work is experimental. The [ledger](coverage.csv) uses wc -l on the
five Rust files, giving 358 source and 1,984 test lines. [Evidence](evidence.json) records the inputs, pins,
results and first mismatch for each mutation.

## Boundary and ownership

The algorithms fit in borrowed values. K chooses whether a stored row is
already composed, whether admission increments the development count,
which dependencies to observe, when a matrix survives and what to do
with a missing local. It scales only the three linear columns before
checking singularity and shear. Polar iteration stops on exact equality
or after 24 steps. A singular product instead retains the rotation from
the longest viable columns. Rank one needs a deterministic choice among
the least aligned axes. Translation stays at its original scale.

The ABI passes a pose in 10 floats, four homogeneous columns in 16 and
a frame in 26 plus a presence bit. K reads and produces the homogeneous
row. The Rust adapter returns those columns directly. K owns the wrapper
defaults, equality, descriptor, byte coding and progress. Incomplete
words leave the cursor at the last complete word. No partial pose is
published. The data dependency supplies the general evolution plan,
reader, writer and error vocabulary in the integrated Rust build.
The store owns alias checks and the lifetime of the actual fallback.
Other groups retain traversal, mutation, publication, watch tracking,
save transactions and storage. [NOTES](NOTES.md) specifies the handoff.

The integration uses a fresh tree with only pose.rs and hier/affine.rs
replaced and an ABI include appended to lib.rs. The overlay checks all
other Rust files under game byte for byte. The original component macro
returns a reference to a static list. The adapter generates those typed
declarations from K's frozen classes after checking IDs, names and
writers against the reference. ROOT is also constant. Every call to list() obtains the ID, column IDs, classes and writers
from K and checks their correspondence with the static Rust backing.
Admission, arithmetic, homogeneous column output, counters, read
requests and field operations also call K at run time. The adapter keeps the Rust wrapper layout, type-level traits,
Debug presentation and static shape plumbing the other crates require.

## Reuse and authoring

The source snapshots under vendor come from game/math
(types, scalar, vector, data) and game/data (types, text, codec) at
Laser aa1a78cb372405ea2f31987c0963ad8d968a8d12. The math license is
included. oracle/project.py walks the needed definitions and prefixes
their private copies for the joined build. The check compares that
result with math.lsrk and needs no Rust input to build production.
The lead supplies game/data's text and digest files. No separate external
math dependency or host numeric helper was needed.

The compiler's shared integer records help other core groups. This
group's Vec3 starts with an f32 and Pose nests records. Importing the
first field gives `public record fields require a fixed-width integer`.
The ordered join keeps one set of definitions. A fixed array of vectors,
optional matrix values across the ABI and direct nested record calls
would reduce packing code. Named operations made the order of the
Rust float expressions explicit, at the cost of longer expressions.
Raw u32 words in the codec prevent numerical NaN canonicalization on
decode. Numerical comparison follows the Rust fixture's NaN convention
and preserves both signs of zero.

## Differential evidence

The first end-to-end slice linked the unmodified crate with the
fallback fixture and tested 404 ordinary, mixed-page, stored and fault
reads. The first direct rustc link failed with
`error[E0463]: can't find crate for exact_game_core`. Cargo's dependency
outputs can span several directories. The runner now derives the search
paths from its JSON artifacts. Each run includes all 37 fixture poses
and 64 seeded inputs, two wrapper descriptions, all 41 lengths through
40 bytes, 101 codec cases, five column declarations and the first unit
tolerance crossing at turn 315.

For private methods the harness wraps the original bodies in a scratch
copy and records the actual inputs and results in test-thread order.
It adds an edge test for singular and reflected maps, finite extremes,
subnormal inputs, NaNs, signed zeros and neighbors of the two thresholds.
The instrumented default run had 39 assigned cases plus this edge test.
The two diagnostic tests run separately. The three-way replay covers
15,114 packets, including 7,946 admissions and 3,265 private edge calls.
The root, data and packet streams passed 239 blocks on optimized native,
forced ASan/UBSan and Pilot, then matched on wasm32. A further joined
test passes a world Transform through admission, recycles the slot and
checks the stale generation on all three arms.

For old_step the three-way replay keeps the first 32 calls of each
operation per test and every 4,093rd call after that. Native K also
compared all 1,701,738 packets from those four tests. The unmodified
tests exercise the complete simulation through the adapter. The
tolerance fixture and repeated-turn test operate directly on math, so
the oracle carries their inputs separately. The watch case observes
the binding without calling affine math. The 64,000-entity timing case
runs through the release adapter. These distinctions matter when
interpreting the trace counts.

One early edit had a stale anchor (`('band', 0)`). Disabling the root
branch also survived because the normal incoming root was identity.
The final replay includes a translated incoming frame with the root flag,
and the band edit targets its named constant. All 57 public single-site edits
compiled and failed comparison against Rust on Wasm. Two more edits
failed the private guard checks. A compiler failure
or unrelated trap fails the mutation runner. This checks selected
changes. It cannot establish exhaustive coverage of the float domain.

## Integration and limits

Standalone Lean verification approved 419 of 482 sites per target,
leaving 63 runtime checks. Production Wasm was 56,227 bytes.
The full 170-source core join passed native64 and wasm32 with 5,945
of 10,806 sites approved on each. The combined Wasm was 711,714 bytes. Tree consumes the new counter record.
The compiler at 378c10b8 diagnosed three calls to gd_utf8 in the standalone
digest join with LSR0102. The silent scan had counted 14 false alarms
in unused vendor bodies. A separate missing dependency in the shared
digest surfaced when the full standalone file compiled. Adding the
lead's UTF-8 source before the digest fixes the join. Valid list IDs
and two malformed byte strings now exercise gd_variant_fingerprint.
All float arithmetic uses typed locals, including the tolerance constants.

Development counters return GcPoseCount with an overflow bit. The
adapter maps overflow to the Rust addition panic before publication.
A raw debug read, own row or uncharged pass-through still succeeds at
u64::MAX. A missing required pose reports whether the entity is live.
A missing optional local is allowed. The private checks also distinguish
short input, short output, bad kinds, invalid widths and reader progress.
Only a single 40-byte field crosses the Rust codec boundary. The reader
retains any trailing bytes. The low fault word selects the participating
HierFault bits, independent of lengths and counts.
The Rust suites below exercise the pose substitution in isolation.

The coordinator changed the pin during verification. The interrupted
archive run could not attest to a single compiler. I reran the whole
check on 2f0700f0 from a fresh archive with rustc 1.100.1. The native
library, ABI source and production Wasm matched the new standalone
build. The earlier kmutate batch used 378c10b8. I repeated the five
targeted survivor rejections on 2f0700f0 as well. This lane ran on
Linux x86-64. The macOS arm64 path has not been run here.

The first integrated suite ended with `558 passed; 1 failed; 17 ignored`
and `Bun 1.3.14 is older than the pinned Bun 1.4.5` from
every_test_file_is_registered. Selecting the installed pinned executable
fixed it. Core then passed 887 tests with 19 ignored. The real dependent
exact-game-drift passed 16. The assigned default cases were 4 old_step,
15 compose and 20 fallback. All three assigned ignored cases were also
run explicitly. The release timing case and the refusal message passed.

The other ignored diagnostic failed on both sides at
fallback_contract.rs:844. The tick sees the new root at x=5 and still
sees the previous child at x=4.5919347. A new child would have x=6.7786026.
The runner requires the exact same panic observation, retained in the
receipt. This upstream behavior remains visible. It is excluded from
the passing totals.

## Baseline

[Raw samples](oracle/bench.csv) are 11 pairs of separate processes in
alternating order. Each warms 200 batches then measures 5,000 batches
of 101 admissions, with the same ten-float buffers and checks against
the oracle after timing. Rust uses release game/math and rustc -O
with one codegen unit and overflow checks. K uses the native release
library including its ABI call. Both use the same Rust harness binary.

Median elapsed time was 13,778,425 ns for Rust and 21,582,112 ns for K
per 505,000 admissions. The median of paired K/Rust ratios was 1.536.
GNU time reported a median process peak of 1,536 KiB on each side.
An earlier wait4 measurement inherited the Python launcher's 10,752 KiB
high-water mark. The runner now invokes time via PATH and converts macOS
byte counts to KiB. Load on the shared machine varied considerably.
This figure includes the ABI call, and only measures the pose operation.

## Independent fault seeding

Using the default seed and limit, kmutate tried 40 edits in each of
the six files in join. The command built the edited copy with the
shared prelude and replayed all three compressed streams under Node.
It also inspected the private state in oracle/edges.lsrk. The comparison
runs against the edited math projection directly, bypassing only the
regeneration consistency check so a source diff cannot count as a kill.

The initial math trial exposed 12 survivors. Widths, empty reads,
reader refusal state, raw double encoding, a short word buffer and
the private root guard reduced that set to three. The six-file pass
then rejected 230 of 240 edits outright, with no timeouts. I isolated
each shear pair, tested ignored local values with nonidentity data,
checked the no-entity read request and supplied nonzero bits under an
absent matrix. Rerunning the five affected edits individually gave
output mismatches. The remaining five are equivalent for the reasons
in [mutation-survivors.tsv](mutation-survivors.tsv).

In the separate handwritten mutation run, the first ordering hit a
checked overflow before observing an incorrect value for the admission,
composition and debug mutations. It failed with an ABI status of 2.
Checking ordinary release admission and the last successful increment
first makes these same three edits return mismatches. The maximum-value
cases still exercise the refusal and the unpublished output buffer.


## Independent audit

[The response](AUDIT-RESPONSE.md) lists the seeded counterexamples,
the generated byte differential and the runtime call instrumentation.
The second seed exposed 11 survivors in a first pass. Direct checks of
integer versus floating encoding, vector widths, minimum normal norm,
the cache interval and the dead-axis predicate eliminated five. In the
repeat, 234 of 240 edits failed. The remaining six are equivalent.
Four also survived seed 1. The two new ones test an unreachable lower
band equality and recompute a cached reciprocal square root. The private
test compares every cache entry against that computation.

The negative control compiles and runs the same adapter probe twice.
Only the generated bindings in these two builds log completed calls.
Restoring both Rust originals produces the same legal API calls with
zero K hits. Logs record the expression and expected export separately
for each invocation. The ordinary core and drift suites and the release
timing run use the original generated bindings.
