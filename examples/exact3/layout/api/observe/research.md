# Observation study

## Development entry checks

[Observed] The development projection fits in eight bits. The Rust method in
unfinished.rs runs unchanged over all 192 valid inputs in oracle/entry.rs.
A separate harvest records the actual method's inputs and answers on the
stock fixtures. The caller owns diagnostic strings and the debug assertion.
The implementation keeps the release path free of guard calls.

[Observed] Each pair in oracle/bench.csv classifies 384,000 jobs and sums
the lengths of the selected messages, alternating order. No kernel allocates.
The input storage counts cover the two projected arrays only. Rust reads
a prebuilt reduced job and K reads prepacked flags via the native ABI.
Across eleven pairs the median batches took 245,875 ns for Rust and
1,091,000 ns for K.
The median of the paired K/Rust ratios was 2.41. Projected storage was
12,288 and 768 bytes respectively, excluding any Vec backing storage.
The samples include warmup and scheduling noise. The K boundary loses time
in this microbenchmark. The different projections and omitted packing cost
make this unsuitable for a shipping speed claim.

[Observed] The scratch manifest and lockfile projection avoid resolving
unrelated git dependencies. The original Rust tree has no layout-specific
AGENTS.md. Production sources follow PLAN.md and the fixed-width rule in
LLP 0041.004. No compiler, shared declaration or reference edit is needed.

## Observation storage and summaries

[Observed] K chooses the ordered question sequence, dirty header, epoch,
serial and outgoing graph commands. The loan uses 74 u64 words, including
room for six full intrinsic entries. This costs 592 bytes per provisioned
slot before graph storage. Rust boxes its rarely used intrinsic data and
reserves only the questions it keeps. The fixed representation trades
memory for a bounded failure path and portable direct indexing.
Graph commands use space before fragment for each box, with the accepted
fragment kept separately. Journal snapshots reset the speculative prefix.
The adapter translates the six logical entries back to Rust cache fields
because other groups access them directly.

[Observed] The differential records before and after, serial and undo growth.
The test-only fixtures exercise seeded solver changes, the seventh request,
anonymous and self questions, serial wrap, pending matches and reuse.
The comparison corpus varies every projected field and both clipping axes.
Private tests check graph command order, multiplicity and capacity refusal.
No new library dependency was needed.

## Saved children and ancestry

[Observed] The runtime directory and overlay set use the same compressed
binary radix index with 64-bit keys. Every descent tests a lower bit.
The tree takes eight u64 words per live entry at peak size, plus any
reserved Vec capacity. Deletion recycles a branch and leaf without
shifting a suffix. The unmodified cold solver ABI requires a borrowed
BTreeSet. Rust materializes that view on first borrow and invalidates it
on insertion. K now enumerates the complete ordered view, including a
possible u64::MAX key. The lead session uses the same wide indexes.
The compatibility functions remain available for existing callers. The current list clone, prefix,
replacement and arena effects are requests to the list and graph owners.
K retirement consumes one mark or overlay per iterator step. The
adapter preserves the iterator upper bound because the Rust arena drops
at most eight values synchronously. Tests replace and remove sets of
zero, one, eight, nine and 33 overlays and drain the release queue. The twelve cases
reach 700 children. Counting and summing patched
positions missed possible permutations, so the final replay also checks
each replacement against an eleven-word bitmap of Rust's exact
replacement set. Poll counts, clamped ranges and resulting lengths must
agree as well.

## Isolated comparisons

[Observed] The K cursor supplies the original space, fresh intrinsic epoch,
solver, checkpoint budget and release action. Rust polls the transaction
owner's future and produces Debug leaves for the diagnostics. K assembles
the diagnostic. The ten cross-job cases return zero, a count, a mismatch
or a refusal. The replay checks all three error strings byte for byte.
The adapter also replays private probes after the two unmodified suites, separately
from the stock test counts. No speed inference follows from these checks.

## Rollback dump

[Observed] K renders session, observation, publication, transaction,
work and reference fields. It sorts table handles by index and generation,
merges the arena counts with the multiset of holds and reports unowned
and missing fragments separately. The Rust boundary supplies Debug bytes
for foreign values, tree text and the existing arena reference projection.
Three committed input and answer pairs cover an empty session, observations
and patches, excess ownership and a missing fragment. The adapter passes
the original rollback checks. The byte vectors exercise retry after eight
bytes and a maximal u64 session. The renderer validates
all byte spans and question ranges before writing. The producer supplies
UTF-8 Debug strings. For the runtime interface it retains those strings
and passes handles. K returns the handle order and literal offsets and
renders a window of bytes at a time. The adapter copies each span
without inspecting its contents. A 512-byte first window keeps small
dumps to one call. Subsequent windows are at most 16 MiB. Each window
requires a new traversal and sort. The literal bytes, leaf strings and
assembled output coexist during final assembly. The logical byte count
is no longer limited to u32. Each metadata plane still fits one K slice.
The high-offset tests use synthetic positions, without a 4 GiB allocation.
K heap-sorts row handles and partitions the owner multiset by its 32
bits. A row offset breaks exact ties. The arena IDs must be strictly
increasing before the merge can consume the multiset. The dump is a
debug path and does not enter layout scheduling.

[Observed] The first combined build at e1c90be60 stopped with
`ValueError: base_compare defined in tree/vendor/base/002/text.lsrk and text/vendor/base/text.lsrk`.
Merging ff3c572c6 resolved the duplicate. The pre-audit lead build resolved
1,915 names. Lean approved 5,289 of 9,420 sites and left 4,131 checks
on both native64 and wasm32.
The group gate checks a smaller joined module. The combined build includes
other group sources and offers no evidence of scheduler integration.

## Evidence and limits

[Observed] The source harness links exact-layout directly for the absent
child and 380-byte empty dump. The probe uses the unmodified crate. For
private inputs a separate copy logs arguments and results around Rust
bodies. All Cargo builds use the original versions with the pinned Rust
toolchain. The unchanged test suites give 115 layout and 65 grid passes
both before and after replacing the group. These include the two compile
failures expected by rustdoc and the release linkage test. The instrumented
layout count includes eight additional private tests. The same stock tests
are counted once.

[Observed] The 407 distinct transition vectors comprise 175 recordings,
205 parent comparisons, twelve saved lists, five dirty ranges and ten isolated
comparisons. Guard inputs are enumerated separately.
The trace saw six flag patterns from 53 fixture names, including two of
the private probes. The enumerator covers all 192 legal combinations. The original tests
do not enter every private branch. The added fixtures include a seeded
sequence starting at 151219. The joined producer test builds a live tree,
rejects a stale generation, fills a one-slot arena, observes a fragment,
applies the scene lookup, checks a stale patch key, rejects an invalid
retain and returns the observation hold. Jobs and txn supply the scheduling
and journal services in the full port.

## Historical results before independent review

[Observed] kmutate tried 40 changes per production file during development.
Of 240 seeds, 211 were reported refused and 29 survived. Two of those
211 required stopping nonterminating mutated native runs at the reference
merge in state.lsrk. The remaining 29 yielded two equivalent changes and
27 entries needing better tests. The original recheck rejected 34
possible positions, including the updated three-bit transaction test.
The pre-audit logs are preserved in commit 08681be82. The separate deterministic faults in oracle/faults.py require a
failing test result for each seed. A compile failure cannot satisfy that
check.

[Observed] Group verification approved 441 of 764 sites on each target.
The other 323 checks remain at runtime. The record import feature cannot
replace the fixed join because the shared records have nested fields and
pass through calls. Repeating edit on each writable loan avoids LSR0105.
The diagnostic builder in state.lsrk supplies decimal, boolean, optional
ID and bounded UTF-8 append operations locally. A short write counts the
remaining bytes and preserves the written prefix. Native three-arm runs
on this Darwin SDK need Apple's linker, selected for laser test alone.

[Observed] The pre-audit gate passed 36 replay tests on optimized native,
native with AddressSanitizer and UndefinedBehaviorSanitizer, Pilot and
Wasm under Node. It rejected all 34 deterministic faults and ran one
additional K producer test on the three native and interpreter arms.
A separate build with RUST_TREE, LANE_ROOT and KPORT unset used identical
K input. The stock, instrumented and integrated copies retained every
Rust test and example file byte for byte.

### First audit preparation

[Observed] After merging the integration branch, the pinned check passed
in a Git archive. The portability rerun hashed the whole extracted tree
before and after the check and got the same digest. The compiler pin now
comes from K_PIN or LASER_PIN and the check reads the exact Rust toolchain
from the reference. Cargo artifact messages name the compiled libraries.
The gate runs the same K sources on every host. Only macOS arm64 was
available to exercise the whole gate here. There is no floating-point
arithmetic or Unicode table in this group.

[Observed] An extra replay build counts entry to every production function
in the emitted C. The first run found three unentered helpers for bookmark
construction and saved run transfer. A new test now checks fragment,
serial, range, generation, child list and loan identities through those
helpers. All 80 production functions ran. The coverage pass uses a separate
binary. Neither the stock Rust tests nor the adapter library is instrumented
by this probe.

[Observed] Guard tests exercise missing and mismatched frame loans, all
32 combinations of frame conditions, undersized cursors, the u32 count
and endpoint limits, malformed spans and six versus seven questions.
Unrepresentable lengths refuse before conversion. The maximum native
dirty endpoint has its own reserved encoding. The state validator checks
question byte ranges before narrowing them. Inline quotient bounds passed
replay but failed Lean's loop checks. Naming the pair, triple and record
counts before their loops fixed the certification error.

[Observed] The combined build resolved 2,158 symbols. Lean approved
5,853 of 10,380 sites per target, leaving 4,527 runtime checks. The
group also built both production targets with the reference and lane
variables unset. The five source rows in coverage.csv total 1,336 Rust
lines by wc -l. The lead subsequently removed the five matching placeholders
from the shared ledger and updated its assignment check.

[Observed] A new kmutate sweep tried 40 edits in each of the six
implementation files. The replay rejected 236 edits. Four are equivalent
under the wire contracts. A tie selects the other copy of the same
minimum, equality recomputes the same overlay lower bound, a full buffer
allows a zero-byte copy and an earlier return has already excluded the
commit bit. The recheck tried both matching columns on children.lsrk
line 159. The first change failed a test and the second was equivalent.
The logs are in oracle/sweeps and the reasons in mutation-survivors.tsv.

[Observed] The first expanded deterministic run stopped with
`[LSR0102] unknown identifier` for c and `[LSR0107] unsupported call target in K`.
A new helper had the same expression as the intended release site.
The gate now requires exactly one site per change and verifies that
a test actually fails for each compiled mutant.

[Observed] The corrected Git archive run rejected all 40 deterministic
faults and passed 42 replays on each of native O3, native ASan/UBSan,
Pilot and Wasm under Node. The joined producer test passed on all three
laser test arms. The two adapter suites passed 115 and 65 tests and
all five private probes matched. The extracted tree had the same digest
before and after. The published evidence matches the joined source hash,
the compiler binary and the five original Rust source files. The lead's
count reader recognized all three suites and the 40 refusals.

## Historical results after the first independent review

[Observed] The new reference cases confirmed two polls for both an
inverted range of 200..100 over 220 overlays and an empty dirty range
over 230 overlays. Prefix and suffix are independent ranges. Each new
poll starts both at the saved lower bound, which can revisit entries.
On the inverted input K now visits 396 positions and yields at 124.
Changing the chunk divisor from 32 to 64 would miss the yield at 225
on the other input. The full-width case exercised an overlay and dirty
endpoint at 2^32 - 1 and a larger endpoint at 2^32. The former adapter
panicked there. The actual Rust job still owns the loan storage.

[Observed] The additional native index client in oracle/radix.rs ran
one million interleaved inserts, replacements, removals and lookups.
It compared cardinality and a lower bound after every operation with
Rust's BTreeMap. Seed 151219 includes boundary keys, clustered keys,
and dispersed high bits. This is a correctness check. There is no timing
claim for the index. The fixed three-arm and Wasm tests independently
exercise the wire representation and loan limits.

[Observed] K formats recorded answers and optional parents. Foreign
input and size fields remain Debug leaves. The count validator refuses
duplicates and decreases before writing. All 155 recording transitions
now compare arena effects, including 186 ordered retain or release calls.
The six private probes matched 387 distinct transitions and three dumps.
The independent Rust binding client caught 34 early returns. It changes
one generated wrapper at a time in a separate executable.

[Observed] The revised standalone build approved 556 of 971 sites on
both targets, with 415 residual checks. All 94 production functions ran.
The combined build resolved 2,500 symbols and approved 6,937 of 12,064
sites on each target, with 5,127 residual checks. That ledger kept
children.rs partial because the cold API borrowed a concrete Rust
set and the lead session used compact flat loans. AUDIT-RESPONSE.md
details both interfaces and the remaining costs.

## Final audit on compiler 91ed8193

[Observed] The clean archive at 8b2aafc57 contained the layout API and
published base snapshots. The full check used Rust 1.100.1 on macOS
arm64. The archive hash was identical before and after. See evidence.json
for the compiler and source hashes. Native64 and wasm32 each approved
575 of 1,006 sites with 431 residual checks. All 57 tests passed on
native O3, native ASan/UBSan, Pilot and Wasm. The extra instrumented
build entered all 96 production functions. All 55 fixed faults caused
failed tests and all 34 binding bypasses failed client assertions.

[Observed] The 123-test harvest includes the new restart and retirement
fixtures. The adapter matched 225 ordered arena operations across 175
recording vectors, the other 232 transitions and three state dumps.
Relinking the three reviewer mutations separately reproduced each
wrong result in restart_vectors. See AUDIT-RESPONSE.md for all 280
exploratory edits and the per-finding checks.

[Observed] After adding the full-table and malformed overlay assertions,
the separate archive at 22a884b3a passed the production build, all
57 replay cases on all four arms, and the 96-function entry check
with RUST_TREE, EXACT3_BASE, LANE_ROOT and KPORT unset. The production
sources and the Rust adapter were unchanged. The standalone index
client matched one million operations and lower bounds.

[Observed] The lead build resolved 2,586 symbols, approved 7,439 of
12,962 sites on each target and retained 5,523 checks. The joined Wasm
had zero imports and passed 66,112 product checks. This was the lead
build command. Only the group ran its full Rust-backed gate. The lead
uses the wide directory and the remaining borrowed BTreeSet projection
keeps children.rs partial pending the jobs API change.
