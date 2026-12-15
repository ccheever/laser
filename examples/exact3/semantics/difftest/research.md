# Contract difftest port study

## Seeded streams

The stream is one editable word. The high half of the 128-bit product
uses four 32-bit limb products. No new primitive or heap is needed.
Release mode determines the arithmetic for out-of-domain integer ranges
and weight totals. The slice API requires a nonempty collection. A zero
bound consumes no word. The replay compares an additional draw after
the compound operations to catch hidden changes in progress. It covers
all default seeds from tests/gen.rs and src/gen/tests.rs at the RNG
boundary. This alone gives no coverage of generator source or scripts.

[Evidence](evidence.json) records the three execution arms and Wasm.
The first mutation sweep missed two empty-slice preconditions and one
singleton boundary. The ABI guard now checks all four cases, including
the state after rejection. A requires clause using !=0 failed the Lean
loop cutpoint. Expressing the same domain as >0 passed.

[Raw pairs](oracle/bench.txt) measure one million below calls with a
changing bound and checksum, optimized for both languages. One warmup
pair precedes nine alternating pairs. Compare median elapsed ns and
process peak RSS. Rust measured 2.22 ms, K 7.28 ms. Both reached 1536 KiB.
This includes one FFI call per K sample. Neither kernel allocates. The
shared host, active builds and range of Rust times make the magnitude
uncertain. This measures a kernel only and gives no replacement evidence.

No Exact3 stand-in is needed for rng.rs. Follow the frozen layout for
subsequent modules. K now plans batches and claims work in each phase.
Process and thread primitives and command handling remain with Rust
and other assigned writers.

## Records and loans

Shared DtRoot, DtCursor and DtFinding now use sibling imports. The build
joins the unchanged private declarations of exact-plan and exact-core to
consume PLAN_MAX_VALUE_DEPTH and CoreSlotId. The lead files need only
these parts of the upstream ports. Base snapshot 006 supplies validation,
Unicode word boundaries, hexadecimal digits and decimal printing. Vendor
copies are checked byte for byte. Plan columns borrow the wire order of
plan/observe. The projection preserves slots with owners and keeps every
derive and resource so K decides shadowing. No local foreign function
stand-in is used. Other groups vendor their own reachable dependencies.

The state lookup uses an explicit stack with the plan depth limit. The
census keeps sorted keys and a membership mask across observations.
A separate step function avoids a failed cutpoint proof on the combined
loop. The mirror keeps sorted slot rows, a compact byte buffer and
ordered child edges. Its property update can survive a later read error.
These modules build as one library. Its site totals include vendored
helpers once. They do not prove semantic agreement.

## Differential results

The lead accounts for 652 lines in four Rust source files and 102 in
refusal_tests.rs. The two refusal tests run against the original runner
and provide inputs at the classifier and census boundaries. lib.rs stays
with compare. The generator and observation driver have separate owners.
The [handoff snapshot](aggregate.csv) also includes the five files in
[compare](compare/research.md). Its status follows the separate ledger
for each writer.

The capture module compiles the original bodies with test-only callers.
For the embedded case modules it records arguments, calls Rust and runs
the original assertions. It collected nine item calls, 38 reasons and
three step batches. The path vectors include the pinned observation-paths
plan and real boot output. Each run compares freshly harvested bytes
with the committed vectors before replay. The supplementary generators
compare one million native cases at each of five boundaries. Repeated
census calls compare the accumulated state. Mirror comparisons apply a
seed then the drawn packet, checking errors, preorder and IDs after each.
The generated comparisons run on the native ABI. The vectors and private
checks also run under the sanitizers, Pilot and Wasm.

| Unit | Inputs in the committed replay | Tests per arm | Selected faults refused |
|---|---|---:|---:|
| rng | 2,004 streams | 16 | 8 |
| state_path | 93 items and 41 paths | 12 | 9 |
| census | 104 reasons and 13 observations | 16 | 11 |
| mirror | 109 packets across 82 traces | 87 | 18 |

All 131 lead tests passed on each of four targets. The lead and
comparison build has 1,336 Lean-approved and 1,082 residual sites.
The 42 cross-module record tests also passed on each target, covering
all 194 fields as parameters and returned values. Totals for isolated libraries
overlap because they use some of the same dependencies. All 46 selected
faults failed a replay. The harness also exercised four slice guards and
rejected early returns in all 15 adapter entry points. The integration
build records the first completed call to each binding in a process.
No return switch is present in that build. The crate exercised all 18
lead exports. The compare checks track additional bindings.

The wider [fault samples](oracle/mutations.tsv) cover all 65 available
RNG changes and 40 per other file. Seed 1 was used throughout. The final
samples refused 182 out of 185 directly. Two changes make an already
redundant delimiter check or a self-copy explicit. One other change
kept the same output on Wasm but continued scanning after a truncated
column. Replacing the condition at mirror line 61 with false and running
the identical replay with laser test failed one of 87 tests in 217.4 s.
The input declares 4,294,967,295 entries and carries no first entry.
The original implementation stops at the first short read. See the
[survivor notes](mutation-survivors.tsv) for these and two equivalents
sampled before the capacity and row release changes.

Initial samples missed an equal-length but different refusal, the Z
boundary of a variant, malformed UTF-8, descending slot insertion, a
short property, a missing child followed by a larger live slot, short
diagnostic and traversal storage, and a non-number with a 16-digit hex
tail. The extra vectors and private tests now distinguish those changes.
The parser also checks the last valid and first invalid nesting depths.
A cyclic private type projection exercises the option traversal budget.

## Integration and limits

The adapter points Cargo at a sibling library in scratch. The gate
hashes the complete original src tree. Replacing files there initially
failed with `gate record is stale`. Keeping the pinned tree intact
fixed that error without refreshing any digest. The unchanged recorded
gate then compared 17 programs and 24 cases successfully. The two
file-only fixture packages are copied into private projects. This avoids
running an installer and leaves package resolution and removal to the
actual consumers.

The default crate run failed the following assertion in both the stock
binary and the K adapter.

    suggest::precision_tests::caltrain_suggestions_survive_without_existing_property_suppression
    suggest_tests.rs:211:25
    not suggested without existing block: caltrain: chooseScheme writes only none

This is consistent with the earlier [observe](../../plan/observe/research.md)
and [lower](../../contract/lower/research.md) runs. The full check retains
the failure and exits nonzero. The dependent's 14 tests passed, including
the program ledger and actual Lean execution. No lead row claims rung 3.

For an extra comparison the two 105-test library executables ran with
`--ignored --test-threads=1`. Both passed five and failed the same five.
[The separate results](oracle/ignored.json) show the four differences
between the 61 plan opcodes and 54 Lean opcodes, plus the timer test's
two receipts where zero were expected. The opt-in state-path test passed.
It runs independently in the standard check, as does the fresh-Lean
gate refusal test. Opt-in tests are excluded from default suite totals.

The adapter converts values and owns physical Vec backing in the Rust
test process. No Rust map or set feeds the next census calculation.
K compacts retired text and dead nodes but preserves surviving property
IDs, including an ID whose record fails later. Edge lists can retain
references to missing nodes, as in Rust. Preorder rescans edges for
each visited node, and replacing text shifts the following bytes. Large
trees and repeated edits can therefore be expensive. The zero-copy
spans require the source loan to stay live. The plan projection and
Rust set reconstruction add allocations to integration. Inputs beyond
the portable u32 slice domain and cycle-producing scene graphs are
outside the measured workloads. The reference also assumes terminating
preorder. The draw benchmark gives no end-to-end speed claim.

One import file now serves the flat difftest records. Separate ownership
for private upstream fields still requires source joining. Keep the
language unchanged for this group. No independent review was performed.

## Joined build and comparison work

The record import experiment covers every frozen type, all 194 fields
and all four targets. The private declarations in the two upstream
type files still require a join. The root check also builds every
landed writer in GROUPS.tsv order. On 9d7587d8 the two groups through
record.lsrk give 1,336 approved sites and 1,082 residual checks in both
the native and Wasm build. The number of sites changes with staged
dependencies. Keep residual checks enabled.

The [comparison study](compare/research.md) records each isolated
oracle, the controlled responses for missing providers, the per-file
mutation samples and integrated fixture calls. The gate uses the
vendored digest, codec and JSON writer. The scheduler uses the vendored
radix functions. The Unix component encoding for PathBuf ordering is local.
The gate also uses its index heap. No test provider supplies answers
to the integrated suite. In the actual crate, the still-unported
compiler, runner, evaluator, scripts and Lean driver are Rust.
