# Format 7 schema and projections

**Type:** Research  
**Status:** Draft  
**Systems:** Exact3, Language, Compiler, Interop  
**Author:** Codex  
**Date:** 2026-12-15

## Compatibility

[observed] The immutable base snapshot 002 supplies text, number, JSON
and digest. No Exact3 runtime dependency is needed by the four build and
test sources. See LLP 0041#parallel-handoff and LLP 0041.004#conversions.
The build uses u32 positions and u64 digest and cell bits. Canonicalizing
before removing prose resolves duplicate decoded keys. The compact tree
keeps token ends indexed by byte. This costs four bytes of scratch per
input byte and makes skipping any subtree constant time. The check exercises
a short destination, a malformed tail and a successful retry. The host
discards scratch on error. Only a successful digest writes the result slot.

[observed] All three arms matched the digest edits, all 60 per-table
answers after prose edits and eight small seeded schemas. Mutations exercise
recursive prose, filtering, opcode ordinals, domain separation and endianness.
The test file also requires opcode debug names and mask partitions.

## Split

[observed] The lead's runner hardcodes a different lane root. A local
runner uses the current lane, Rust toolchain and Cargo artifact paths
reported by Cargo itself. The frozen type file has private declarations,
nested records, sums and bools. Record arguments such as PlanTable still
require a join. The standalone target flag also requires flattening the
vendor imports for the two explicit targets.

## Review

The lane forbids reviewers and remote commands. Astra 6.3, Fable and Neon
remain open. No independent assessment, ratification or adoption.

## Baseline and first row build

[observed] The first rustc link reported "could not parse bitcode object
file". Matching the workspace's thin LTO fixed it. The first successful
bench run is oracle/baseline.csv (ns per parse and core digest, Rust, K,
Rust control). K allocates three caller loans totaling 6N + 64 bytes
plus the eight-byte answer. This is 476,872 bytes for N=79,468 plus
stack, allocator overhead and input. Rust materializes a Value tree.
Its process cost needs measurement. Rust stays in place.

[observed] An overlapping lead helper led to "duplicate Lean function 9".
Using the existing range validator removed the duplicate. Hoisting
record-field loop bounds fixed cascading cutpoint failures. The 32-byte
arena probe returned "pilot=Ok(1) arm1=`test_plan_schema_full 0 0`
arm2=`test_plan_schema_full 0 0`". See oracle/arena_probe.lsrk for the
smaller failure. The rollback test starts with 124 cells in a 1024-byte
arena, retaining exactly four free cells. One replace mutation first
survived (6/6 passed). Comparing the actual replacement fixed the test.

## Generator and integration

[observed] The integration update c1d03708 added a portable audit rule
and the lead's debug and pool modules. check.sh emit accepts an absent
Rust tree and uses Node to run the K Wasm generator on the unchanged
schema snapshot. check.sh also compares native output byte-for-byte.
The schema fields match all 259 frozen fields across 60 tables. Only the
canonical input is frozen here. All generated K and Rust stay in scratch.
The first adapter run failed with E0463, "can't find crate for exact_plan".
Passing the compatibility library as a dependency search directory to
both rustc and rustdoc fixed transitive discovery. The first combined
runner passed an integer argument to subprocess ("expected str, bytes
or os.PathLike object, not int"). Passing the decimal count fixed it.

[observed] The lead file hash remained stable. Explicit targets use
flattened imports. The native digest replay uses a real sibling import of
PlanSchemaCursor. The declaration is a pair of public u32 fields. The K
implementation of the digest keeps calls involving an edited cursor local.
The unchanged Rust caller lends an actual Vec through to_mut. The Rust
adapter owns this compatibility storage. K selects the row, computes the
static projection, materializes its cells and advances the iterator.
Compatibility code still copies into Rust types, including an extra
temporary flat Vec on first mutation. There is no Rust algorithm fallback
in the K library. Integrated performance remains unmeasured.

## Measurement

[observed] See oracle/paired.csv for the repeat, with the same columns as
oracle/baseline.csv. The workload uses 12 calls per observation, rotating
the order of Rust, K and the Rust noise control. Drop one warmup and keep
11 triples. Wall times include allocating and freeing temporary buffers,
input parsing and hashing, excluding builds. Rust uses the shipping digest
source with opt-level 3 and thin LTO. K uses the release static library and
its checked ABI. The first median paired K/Rust ratio was 5.04 (sample
quartiles 4.52 to 6.09). The repeat was 4.58 (3.45 to 5.81), with median
1,096,545 ns K and 264,302 ns Rust. The repeat's Rust control ratio was
0.96 (0.66 to 1.04). A busy machine, different JSON representations and
different optimization boundaries preclude attributing the gap to a
particular instruction or to K alone.

[observed] A separately instrumented build measured peak requested live
heap including the K caller's scratch. Rust reached 381,269 bytes over
3,056 allocations and reallocations. K reached 476,872 bytes over three.
Both returned to the initial live count. This excludes stack, allocator
overhead and static data. The slice-only K digest has no host allocations
besides its caller loans. No parity claim. Keep shipping Rust.

[inferred] Test replacing the byte-indexed tape with a dense token table
and streaming canonical tokens directly into the hash before proposing
syntax changes. This experiment found no need for new syntax. Existing
record-import and proof-feedback work covers the observed friction.

## Final projection and digest pass

[observed] After merging the lead's pool, a mutation accidentally selected
the string iterator's decrement and survived (7/7 passed). Restricting the
mutation to the row section fixes its target. The combined build also
checks duplicate declarations. Test fixtures project each field and write
the row back through the typed append and replace functions. The wire-only
file runs without Arena, including both bad indices for each layout.
The hosted arena build still reports "unknown type name 'LaserArena'"
for wasm32. WORKAROUNDS.md 06, 09 and 11 match the local probes.

[observed] The final run in oracle/final.csv follows the digest result
change to a checked record. Median 912,760 ns K versus 186,038 ns Rust.
Paired ratio 5.05 (quartiles 4.33 to 5.68). The control ratio was 1.003
(0.93 to 1.13). Heap totals were unchanged. Benchmarks exercise exactly
one schema. There is no measurement of other hosts, integrated plan
loading, code size, ownership transfer overhead or the worst case for
long runs of interleaved table edits. Retaining superseded cell runs
can make that pattern quadratic. Generate tables in order where possible.

[inferred] Keep the structural source split and explicit arena limits.
The cursor form helps with retry and the slice entry helps Wasm. Review
would need to challenge the Rust comparator and quantify those extra
compatibility copies. No new language change is proposed by this lane.

## Reproduction and coverage

[observed] The first repository check reported "ref-check: FAIL — 270
LLP docs, 987 refs in 4292 files, 86 errors, 0 unchecked". The checker
treated the Exact3 schema's 85 references as local Laser references.
One K comment made the same mistake. The comment now names the external
study. The pinned JSON travels as a gzip fixture. Both native and Wasm
emitters read the same decompressed file in scratch. It compares equal
to all 79,468 bytes of the pin. With RUST_TREE absent, emit produced the
same three files. Repository checks then passed, including 22 caps tests.

[observed] The three builds agreed on 85 distinct tests across generation
(3), metadata (1), typed projections (60), row behavior (7) and hashing
(14). Replaying nine short cases gives 94 executions per build. All 15
seeded K changes failed their replay. The stock build script agreed with
the native K generator on 63 input variants, including 61 rejections.
Those cases sample the validation surface. They do not establish exhaustive
coverage of schema edits or every refusal path.

[observed] Lean approved 1,039 of 1,678 sites in the generator, 23 of 34
in the wire reader and 1,020 of 1,107 in the native row module. Residual
checks remain enabled. The wire reader is also part of the row module.
The original Cargo suites passed 164 tests for exact-plan with three
existing ignores and three for exact-plan-observe with no ignores.
The adapters only replace this lane's three build sources. These results
cover the schema group alone.

## Audit at 378c10b8

[observed] The results here supersede the previous toolchain's counts.
The reader changed upstream. The first run failed with "[LSR0102] Error
line 899:2 (16055..16104): unknown K function `base_validate`". The
native rows build now joins the immutable base text implementation before
the reader, stripping its ABI export annotations in scratch because the
generator already exports those functions. The boundary test lends one
and two bytes of the same two-byte UTF-8 scalar. The ten hits for schema
in the silent-findings inventory are generated names. The projection suite
calls read, append and replace across all 60 layouts. No f32 literal
arithmetic occurs here. Both the one-byte arena probe and the reproducer
ending a loop at a field now pass. Freestanding compilation of the store
still fails with "unknown type name 'LaserArena'". The shared record
probe still says "public record fields require a fixed-width integer".

[observed] The build driver depends on the frozen lead declarations,
the base snapshot, K and its host utilities. The check takes Rust and
toolchain locations from the environment. It writes only to scratch.
The Rust vectors are a compressed copy of the harvest output. The runner
compares them against a fresh harvest. The generated file hashes check
determinism and preserve the exact text used in the mutation run. They
are separate from the layout audit and the independent Rust answers.
All timing, executable and Cargo runs in this lane were on macOS arm64.
Linux x86-64 has no local execution result.

[observed] The generated parameter, default, return and operand lookups
now select a static slice through the K wire check. For owned rows the K
cursor supplies positions for code and data traversal. The compatibility
adapter still lends Rust containers, calls callbacks and formats Rust
values. A bad span used to come back as an empty range. The adapter now
panics on refusal and preserves the valid zero-length span at u32::MAX.
Out-of-domain argument and row counts are checked at conversion. Width
accumulation is u64. The original code and tables are compared to the
overlay before the two suites run.

[observed] Two extra changes to the pinned input passed the reference
build step and failed the initial K checks. The Rust generator accepts a
duplicate header name and an empty non-lent extension. K now checks
field-name uniqueness in tables and requires nonzero width on the two
lent tables. These are build-script acceptance checks. Only the frozen
Format 7 declarations were integrated. The suite does not claim arbitrary
schema changes yield compilable downstream types. In particular the
other groups' collection constraints still apply. Removing the header
entirely failed in Rust's build/collection.rs with "range start index 1
out of range for slice of length 0". The standalone schema validator
permits the default empty header, as in build.rs. The Cargo overlay
invokes the separate collection generator.

[observed] The first combined metadata probe for the mutation executable
reported "Lean certify gate failed on `program`" for the large nested
fixture. The normal check retains its full three-arm replay. The mutation
runner compares complete emitted output hashes and uses focused smaller
descriptor cases. The small-fixture test first reported a mismatch at
the case with 32 defaults. Its 1,024-byte scratch ran out before reaching
validation. Raising its scratch to 2,048 bytes made the test check the
expected rejection code. Direct emitter tests walk backwards from the
last successful write and try shorter loans. Cases cover the core and
table hash scratch separately, empty arrays, sentinels, rejected edits,
high mask bits and the full wire count boundaries. The malformed input
tests check which group refuses before output generation.

[observed] The final retained sample has 569 faults across the group's
16 top-level files. The declaration-only cursor has zero candidate
faults. The hash helper has nine. Each remaining file contributed 40.
The command rejected 560 and accepted nine. See [the raw fault
records](oracle/mutations.tsv) and [each reason](mutation-survivors.tsv).
The sample covers the owned K files. The vendor snapshot and other
groups are outside its scope. kmutate counts compile failures, traps
and differing answers as refusals. This is a sample of faults, with
no guarantee about unsampled edits. No reviewer was convened.

[observed] The new toolchain repeat in oracle/audit.csv used the same
11 triples and one warmup. The median was 1,025,642 ns in K and 217,722
ns in Rust. The paired time ratio was 4.51 (quartiles 3.80 to 5.51).
The control ratio was 1.05 (0.85 to 1.28). The same requested live heap
peaks and allocation counts recurred. The benchmark is still a single
workload on a shared host. Keep the shipping version.

[observed] The final clean archive at 1943238e4 ran all 51 recorded
commands. The suite included 112 executions on each of the three arms
(101 distinct, 11 repeats), 94 native boundary and capacity cases, 15
seeded K failures, 71 Rust build-script comparisons (5 accepted, 66
rejected), 240 Wasm reader cases and five native adapter cases. The
unchanged Cargo suites passed 164 and three respectively with the same
three plan ignores. A second invocation with RUST_TREE unset produced
identical output hashes. The schema archive files were byte-identical
before and after both invocations. The local runner copied the verified
receipt out of scratch after the run. The newline count is 1,264 across
the four original files. The earlier 1,268 counted an extra line per file.

## Independent audit response

[observed] The reviewer refuted rung 3. The current
[ownership ledger](coverage.csv) supersedes earlier claims. All four
files stop at rung 2. In particular, the arena exercises in the direct
K replay did not establish who grows the integrated Vec. The unmodified
Rust callers borrow the Vec itself. A K cursor and a K bounds check leave
those edits under Rust ownership. The build and digest rows also name the
remaining Rust serialization and dispatch work. The lead's aggregate
table at 57ddbe47c still duplicates these paths. I recorded the four
corrections for the lead in the lane handoff.

[observed] A second split cost came from sharing text between a build
generator and a hosted reader. Removing export annotations did not
remove four global definitions. macOS accepted the pair of archives
and Linux rejected it. The hosted build now combines the two users in
one translation unit. The check counts definitions in that archive.
The standalone generator remains usable without the hosted store.
The current lead's group runner removes the receipt in a disposable
checkout. The schema runner fills that vacant path while preserving an
existing tracked receipt and emitting its fresh evidence in scratch.

[observed] The [audit response](AUDIT-RESPONSE.md) lists the original
mismatches and regression vectors. The first red differential replay
failed 17 of 32 cases. A second experiment over combinations of twenty
names, twenty extensions, nine tables and three modes found 18 signed-zero
differences. K had compared the serialized tokens byte for byte. Rust
compares JSON float values for selection and serializes the chosen values
with their signs. Scalar and nested cases failed on all three arms before
that fix. After the fix the cross-product passed 10,800 of 10,800. The
adapter produced the same complete harvester stream as the pinned Rust,
including the panic decisions.

[observed] The paired repeat in [oracle/response.csv](oracle/response.csv)
uses the protocol under Measurement above. The median times were 958,906 ns
for K and 176,777 ns for shipping Rust. The median within-pair K/Rust
ratio was 6.06 with quartiles 5.29 and 6.56. The Rust control ratio was
1.04 with quartiles 1.00 and 1.11. Peak requested live bytes remained
476,872 in K over three allocations and 381,269 in Rust over 3,056
allocations and reallocations. Both returned to baseline. This measures
only parsing and the core ABI digest on a shared machine. Integrated
performance and adoption remain open. The group baseline shows a loss.
No reviewers were convened in this lane and no language change is proposed.

[observed] Clean archive 166150558 passed the 61-command check on
macOS arm64. The 129 distinct tests and 38 short repeats on each arm
include 44 digest tests in the full replay. All 19 deliberate mutations
failed, including s1, s2, s4 and s7 with 1, 1, 1 and 3 failing tests.
The native run passed 94 capacity and refusal probes, 71 schema variants
(5 accepted and 66 rejected) and five adapter boundaries. Cargo passed
164 plan tests with three existing ignores and three observe tests.
The wire module passed 240 Wasm cases. The hosted arena probe remains
unsupported on Wasm with "unknown type name 'LaserArena'". Lean approved
1,074 of 1,771 generator sites and 24 of 35 wire sites per target,
leaving 697 and 11 residual. The native hosted library includes both
and had 2,096 of 2,875 sites approved, leaving 779 residual.

[observed] The receipt checks two preflight runs. Run 0 supplied 13
files. After the scalar and absent-token probes were added, run 1
supplied all three joins that read those probes (digest, hash and json).
Of 569 sampled changes, the runner rejected 560. The nine equivalent
changes include a strict numeric-prefix comparison explained in
mutation-survivors.tsv. An earlier archive run was stopped during row
tests when signed zero exposed a new failure. Its receipt was discarded.
The final archive remained byte-identical through the full check and
a separate emit with RUST_TREE unset. The repository gate passed.

## Second independent audit and compiler update 3

[observed] The reviewer confirmed Linux linkage and the first round's
malformed-schema results at aa1a78cb3, but found new discrepancies. The
[second audit response](AUDIT-RESPONSE.md) supersedes the first report.
The initial Pascal pass differed on 21 Unicode 18 scalars. All differences
disappeared after adopting snapshot 006. The check now compares both
lowercase and uppercase sequences, as well as Pascal conversion, against
the pinned toolchain for all 1,112,064 scalars. Joining verbatim failed
with "mixed indentation" because the digest implementation uses two
spaces. The scratch join normalizes only indentation and imports.

[observed] Validating unstripped declarations and using a separate
constructed-Value entry fixed the three enum cases and the digest
nesting failures. The original table wrapped in two more containers
could exceed the parse limit. The bridge now accepts sorted compact
bytes from serde_json. Its iterative index uses one u32 per input byte
for token ends and stores a parent link in each still-open token. The
Rust bridge constructs the envelope and serializes the Value. For
source bytes K parses and orders the entire input itself. The source
limit remains 127. The adapter depth check includes 512. The build
bridge still uses Rust derives for Schema, Table, Field, Opcode and
StdlibEntry to supply the other groups.

[observed] In the first direct comparison, replacing a collection
field with enum:_my_enum made the Rust collection generator fail at
collection.rs:296. Appending the field to the last extension table
isolated the declaration behavior. Original Rust emitted the new enum.
Old K returned -5. Both now emit it. Two more cases require rejecting
a number and an empty list as declarations. The malformed-schema
manifest compares build acceptance. The exact panic strings in the
private Rust build helpers are outside the K status API.

[observed] The generator uses Cargo artifact paths, including both
serde_core feature sets and the derive library. Keeping only the last
rlib per name lost the build-time serde_core and rustc reported E0463.
The pinned validation functions and emitted Rows body run on the
reference side only. Both stock suites now run on the same host as the
overlay before their totals are compared. A separate instrumented
binding requires successful K calls and tests early returns in 25
adapter paths. Returning stock Rust digest answers failed with
"missing K call value_digest". No changes to test files in the Cargo
overlay were required.

### Performance

[observed] A diagnostic sorted-object run compared the preceding library
from the first audit with the updated one. Both received the same
canonical bytes and had to return the stock digest. These are single
wall-clock observations, including parsing, scratch and hashing. The
libraries differ in compiler and source. Treat the table as a scaling
check. Snapshot 006 detects increasing runs, avoiding the old repeated
walk from the first key. The current check records fresh numbers as
sorted_object_ns in the receipt.

| Keys | Input bytes | Previous K ms | Updated K ms | Rust ms on repeat |
|---:|---:|---:|---:|---:|
| 200 | 3,091 | 0.716 | 0.056 | 0.051 |
| 1,000 | 15,891 | 14.684 | 0.232 | 0.171 |
| 4,000 | 66,891 | 185.890 | 0.887 | 0.758 |
| 10,000 | 168,891 | 1,202.118 | 2.161 | 1.977 |

[observed] On the primary pinned-schema comparison the [eleven paired
observations](oracle/round2.csv) give median times of 544,725 ns for K
and 184,138 ns for shipping Rust. The median paired ratio is 2.94
with quartiles 2.87 and 3.09. The control ratio is 1.05 with quartiles
1.00 and 1.14. Requested peak live heap was 476,872 bytes for K over
three allocations and 381,269 for Rust over 3,056 allocations and
reallocations. Both returned to baseline. No adoption or integrated
parity claim. No external reviewers were convened in this lane.

### Group integration

[observed] The lead removed the duplicate coverage rows. Its snapshot
002 now conflicts with the eight dependencies required by schema. At
aa1a78cb3 the aggregate source selector raised "conflicting digest.lsrk
snapshots". The lead also orders only a subset of the new dependencies.
A scratch join prefixed fields, text, number, radix, pull, ignore, json
and digest from 006 once, then the 93 sources in the lead's production
order. Native Lean verification passed with 5,458 of 7,574 sites approved.
This proves the proposed join verifies. The lead still needs to update
its source selector and rerun the aggregate checks. The lane's edit
scope excludes that file. The lane handoff records the exact recipe.

### Clean archive at a9bb2e132

[observed] On macOS arm64 with compiler 2f0700f0 and rustc 1.100.1,
the 80 recorded commands passed their expected outcomes. The normal
suite ran 134 distinct tests and 42 short repeats on each of optimized
native, sanitizer and Pilot. The 75 original build comparisons gave
seven accepts and 68 refusals. There were 99 additional native probes,
240 Wasm reader cases and 10,800 direct digest comparisons. Both stock
and overlay passed 164 plan tests with three existing ignores and all
three observe tests. All five native adapter boundary checks passed.

[observed] All 12 generated comparisons reached one million each. The
receipt separates successes and refusals for every entry. The 22
explicit K changes failed, including s4b in one short test and n4 and
n4b in test_plan_limit_72 and test_plan_limit_71 respectively. The
16-file sweep refused 557 of 569 edits. The three joins reading the
digest fixture were rerun after adding the short table, missing ordinal
and prose-only probes. The other thirteen files retained their current
results. Each of the twelve survivors has an equivalence explanation.

[observed] Lean approved 1,305 of 2,118 generator sites (813 residual)
and 24 of 35 wire sites (11 residual) on both targets. The hosted
native module approved 2,327 of 3,222 sites (895 residual). The
freestanding arena probe still reports "unknown type name 'LaserArena'".
The separate emit with RUST_TREE unset regenerated all three outputs.
Both runs left the schema archive unchanged. The repository gate passed.

## Third audit and compiler update 4

[observed] The independent review of 3b5476346 confirmed the four
conservative coverage rows and all six preceding fixes. Its remaining
findings and regressions are in [the response](AUDIT-RESPONSE.md).
For R3-4 I ran the 33-byte width-seven loan before the fix. The native
test executable reported 2 for the failing ragged case. The same replay
now returns 0. A supplemental local comparison using the original Rust
Row implementation and the hosted adapter also checked a million
width-seven loans with lengths from zero to 63. It included 843,750
ragged loans. All materializations, last rows and out-of-range reads at
2^32 agreed. The regular check uses the deterministic width-fifteen
grammar and the committed width-seven regression.

### Digest and build ownership

[observed] The original integration used serde_json::to_vec for a typed
Value. That moved numeric spelling and escaping into Rust. The current
adapter borrows the existing map order and raw values. A preorder view
uses two u64 words per node and a single string pool. K uses the existing
scratch buffers as a stack, quotes strings with base_quote, emits numbers
with base_display and base_digits and writes punctuation and the
single-table envelope. A short buffer retries with fresh storage. The
compact Value entry remains separately tested. An absent raw table index
is invalid while a caller of table_digest can explicitly supply null.
The harness keeps those two populations separate.

[observed] The build bridge previously repeated the parse and deserialized
Schema, Table, Field, Opcode and StdlibEntry in Rust. The compatibility
generator now exposes its validated token index and canonical bytes to
the projection. It uses base_unquote on each requested string. The
harness adds Debug and PartialEq to its copies of the reference structs
to compare every projected field with the original Deserialize result.
The first full overlay failed with E0277 because collection::Envelope
and AccountOrigin deserialize Vec<Field> from their collection.json.
Keeping only that shared Field derive fixed the build. The overlay still needs the Rust
struct constructors, defaults, file operations and orchestration for
the unmodified collection, codec and check_code generators. It computes
each requested table digest through K from the original bytes. This
repeats parsing for each table. A shared build owner could reuse the
token tape inside the joined K module after the companion ports land.

[observed] A call trace alone allowed the Pascal discard fault to pass.
After each successful binding call the new probe can alter the actual
data word or output byte. The probe caught its own ineffective perturbation
of a boolean predicate when a remaining count changed from two to three.
Changing it to zero makes the observation discriminating. The normal
Cargo build links the uninstrumented binding.

### Compiler, ownership and split costs

[observed] At 74a884c05 the unmodified lead selector collected 128
sources. The combined native module passed Lean with 6,364 of 9,057
sites approved. This resolves the previous snapshot conflict. The
plan/schema entries in STALE-BASE.tsv still referred to 001 and 002.
Replacing those files with 006 produced no byte changes. All eight
dependencies match the published snapshot. The numeric PlanSchemaCursor
import works. A public PlanProbe with lent: bool still fails with
"public record fields require a fixed-width integer, f32 or f64".
We continue to join the frozen nested and boolean declarations.

[observed] The full Wasm store now builds. Internal arena handles stay
in K. The caller lends input, layout and output slices. Wasm tests
exercise allocation, fresh calls after short destinations, ragged
inputs and surrounding canaries. Integration with the frozen Rust
interface still needs an actual Vec<R>. Once lent to a caller as
&mut Vec<R>, that storage can be replaced, reserved or cleared without
returning through an adapter call. There is no valid K arena handle
that can serve as that reference. Publishing the K store for subsequent
edits requires changing the callers to explicit edit operations.

[observed] Native Lean approved 1,348 of 2,188 generator sites and
2,371 of 3,294 store sites. In the store report the three new Value
functions retained 25 checks. These cover cursor and pool bounds, depth,
even node pairs, numeric casts and return sizes. The quote helper retains
three checks on the validated type prefix. The row bridge retains the
remainder subtraction and output index checks. The executable checks
remain active. The tests shorten the destination at every byte in two
typed documents and exercise short stacks and malformed node streams.
A long single test exceeded the Lean cutpoint check in development.
Splitting fixture construction, capacity and malformed cases retained
the probes and passed certification.

### Paired baseline

[observed] [Raw samples](oracle/round3.csv) record nanoseconds per
core ABI digest of the pinned format.json. Columns are optimized
shipping Rust, direct K, a repeat of Rust and the hosted Value path.
The hosted path includes constructing the Rust Value and lending it.
The three implementations checked the same digest. The release oracle
uses Cargo JSON artifacts and standalone thin LTO. Disabling Cargo LTO
without embedding bitcode first produced "Can't find section __bitcode".
The benchmark now requests bitcode for its final rustc link.

| Path | Median ns | Median ratio to Rust | Paired quartiles | Peak requested bytes | Allocations and reallocations |
|---|---:|---:|---:|---:|---:|
| Rust | 184,062 | 1 | — | 381,269 | 3,056 |
| Direct K | 553,566 | 2.97 | 2.63–3.76 | 476,872 | 3 |
| Rust repeat | 194,090 | 1.03 | 0.61–2.96 | — | — |
| Hosted Value | 747,882 | 4.64 | 3.27–5.89 | 903,699 | 3,069 |

[observed] All measured heaps returned to baseline. These counts exclude
stack and allocator overhead. Eleven paired rounds on the shared host
show substantial scheduling noise even between Rust controls.
[inferred] K has no demonstrated parity. Retain shipping Rust. Reuse
the build tape and profile the integrated bridge separately before
considering adoption. Lane instructions excluded external reviewers.

[observed] The control spread prompted [two more runs](oracle/round3-repeat.csv)
of the same binary. Across all 33 pairs the medians were 184,177 ns
for Rust, 547,680 ns for direct K, 188,500 ns for the Rust repeat and
712,121 ns for the Value path. The direct paired ratio had quartiles
2.34, 2.95 and 3.37. For the hosted path they were 3.46, 3.98 and
4.79. The control's quartiles were 0.77, 0.99 and 1.65. These data
support keeping the current Rust implementation.

## Clean archive verification at 8ab742c86

[observed] The 91 commands in the fresh receipt passed their expected
outcomes. The three-arm suite ran 144 distinct tests and 48 short
repeats per backend. It refused all 27 explicit mutants, including
M7 at test_plan_validation_8, M8 at test_plan_validation_12 and M16
in the short digest suite. Across 17 implementation files kmutate
seeded 609 faults, refused 594 and left 15 documented equivalents.
The declaration-only cursor had no candidate. The original sweep was
repeated for rows and wire after augmenting the descriptor tests and
for validate after augmenting flag and default cases.

[observed] Stock build comparisons covered 86 inputs, with ten accepted
and 76 refused. Every accepted projection matched all five Rust types.
The suite passed 110 native limit probes, 10,800 digest comparisons,
15 seeded million-input comparisons, 33 depth cases and casing over
1,112,064 Unicode scalars. The Wasm reader passed 240 cases and the
Wasm arena passed 30. The three generated outputs matched byte for byte.
Lean counts were identical across native64 and wasm32 for each library.

[observed] Both stock and overlay passed 164 exact-plan tests including
the five digest cases, with three existing ignores. All three dependent
exact-plan-observe tests and five adapter boundary tests passed. All 27
omissions and 27 altered answers were detected. Both substitution controls
failed as required. A second emit without RUST_TREE succeeded. The two
runs left the archived schema directory unchanged.

[observed] The repository check first timed out twice in reference
validation. The standalone validator found zero errors. An unchanged
retry passed in 58.20 seconds, including all 22 caps tests, issue
format and 1,978 references in 299 LLP documents.
