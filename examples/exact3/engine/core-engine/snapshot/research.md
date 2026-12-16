# Snapshot experiments

The first workload builds child adjacency for 128 admitted nodes, reused
storage and many equal orders. Keep all ten alternating pairs and compare
the complete directory and IDs after each pair. The [first run](baseline.txt)
used 1,544 bytes of writable tables in K and 11,352 bytes of Rust Vec storage
including the Vec headers. This excludes the shared input, stack and ABI.
Rust preallocates eight entries for every bucket including empty ones. K
also checks the row domain and produces a first-Each table. Both costs
limit the inference about the shipping implementation. K was slower in all
ten pairs. No replacement or integrated performance claim follows.

Both embedded fixtures and five seeded permutations gave the same directory
and order in Rust and K. Two private checks cover empty input and refusal.
The seeded stable-tie and first-Each faults failed the replay. K owns
grouping, stable ordering, range checks and directory storage layout.
The caller supplies capacity up front. The directory can be discarded
as one allocation on refusal. The Rust adapter currently reifies the
nested child vectors to satisfy the rest of the builder.

## What is compared

There are two tests inside the assigned Rust sources. The harness reads
the row-sharing contract from the pinned source, compiles the blog fixture
and opens the same article. It also opens the home and missing-article
locations. Rust supplies the ordered view IDs, parents, sites, lexical
path steps and collection roots. The compact builder vector checks offsets,
variants and arm numbers. Row values are opaque to this traversal.
The first two-row example additionally checks aliasing of the two frame
links in each row and separation between rows. A list fixture produced
from the same contract supplies 35 rows to exercise the 32-row cold cap.

The oracle links the original Cargo artifact. Private methods require
additional observations. The harness compiles copies of the private index
and helper modules with entry points appended. A separate observation
module taps evaluation results at the two region call sites to obtain the
inputs to the traversal. Expected sites and paths always come from the
unmodified public API. A private scope probe constructs lexical chains,
queries the original scope and records both hits and misses. The probe
removes the unrelated live-engine impl from its copy. No reference edit
or test edit is needed. Tapping inputs bypasses the evaluation leading
up to the branch, so even an exact traversal does not verify evaluation.

The primary-key vectors include every byte of the recognized article
lookup changed individually, operand reversal, a predicate return, suffix
and nested-program faults, duplicate keys and table collisions. The
step-cache vectors visit programs forward and backward to distinguish
allocation from hits. Dispatch, PC and full operand words are compared. Directory
identities are canonicalized in first-observed order. Scope handles are
local to a single plan. Derive cache admission is tested separately from
evaluation with private tests for constants, snapshot roots and foreign
plans. No test establishes end-to-end evaluator completeness.

## Ownership and dependencies

The persistent native path uses a generated CeSnapshotMount session per
candidate. The owner binds code before evaluating a component argument in
the parent scope. A value binding exists only on success. A slot resumes
at its saved leaf and previous link. Storing a missing slot arm masks an
outer use of the same definition. K assigns preorder view IDs and retains
the list links even when nested lists interleave. A first operation loan
builds the tree and a second loan contains only live overrides. Both are
applied before publication. A refused write restores the caller tuple
and drops the candidate. Operation arguments remain alive until K confirms
publication, then the adapter drops the loans.

ce_frame_export currently exports the entire candidate for item, index,
bound and cut reads. Each such query uses linear scratch, so repeated
reads during a growing traversal can cost quadratic total work. The
owner uses ce_frame_lookup directly for bound slots and component code
and values. Path conversion walks only the requested branch. Node pairing
and lookup use the shared linear scans. The Rust API needs stable borrowed
collections and leaf references. The adapter materializes these lazily.
The only shared identity in a borrowed frame is a K handle. Values, code,
strings and style operations still have Rust payloads.

The generated scratch join uses one copy of the shared engine types. The
integer record import update did not remove a duplicate declaration here.
The builder and evaluation code need dynamic frame chains and access to
multiple mutable tables. Each retained frame has a previous index. Uses
record an explicit slot link so returning to a caller drops the correct
prefix. Linked storage avoids a per-node copy of the frame stack. Callers
lend storage and reclaim the whole candidate on failure. Empty handles,
checked capacity, malformed input and ordinary domain refusal have distinct
results. The current traversal consumes recorded subject values. On a
missing subject it requests more input and needs replay from the start.

Vendored K is copied without source edits. oracle/deps.py selects just the
necessary declarations and removes public entry annotations in the scratch
join so the adapter exports only this group's functions.

* base/006 supplies UTF-8 and JSON escaping. num supplies decimal parsing
  and shortest rendering, including normalization of negative zero.
  Snapshot 006 changes JSON helpers outside the selected fragments.
  The check verifies both complete vendor files against the current base.
* engine/core-eval supplies instruction decoding and lowering. K uses
  two-word executable records. Only the integration layer needs the
  evaluator's native function pointers. Its public handler tables
  reify the tags for cached and uncached steps.
* plan/analysis supplies viewport fields and defaults. Its vendored plan
  reader supplies counted-value and UTF-8 checks. A reduced plan directory
  preserves the original column numbers and strides.
* Local K work includes stable child grouping, an open-addressed first-hit
  table, the empty/sentinel convention for handles, the frame walk, scope
  resolution and explicit landing acknowledgements. The caller supplies
  typed payloads. K interns field names by byte span and resolves collisions. No platform transcendental operation is used.

## Evidence limits

The adapter preserves the original tests, copies the engine into scratch
and replaces selected bodies with runtime calls to the compiled K library. The stock and adapted Cargo
builds use distinct target directories so a warm artifact cannot silently
select a different engine. The adapter still has to materialize Rust
collections for untouched consumers. Host delivery, style application and
retained session ownership need a coherent engine-wide interface. Testing
a decision in isolation cannot justify credit for those operations. The
engine contract test fails to compile on the reference pin with the same
missing Links.clipboard field seen with K. The library and real dependent
are run separately even after that failure.

## Compiler update and mutation findings

The duplicate
guard runs on every full build. The three eq_at sites all have a length
check and a literal two-byte needle. Primary-key comparisons use an
explicit bounded byte loop. Constant analysis uses one K arena to store
the suspended parent and program counter in a single u64 per derive.
The validator checks bounds before taking a code slice.
The vendored formatter binds its two f32 thresholds to typed locals.
The remaining decimal literals in those expressions operate on f64.
The largest production local array is 800 bytes. Replay has a 32 KiB
step array. Wasm links with a 1 MiB stack and executes under Node.
The silent findings list names an inset in the lead's paint group which
already has a typed f32 cut. No affected snapshot source was listed.

A pair of traces made the cache boundary clearer. First, an unrecognized
find is an ordinary program, whereas a malformed uncached program has a
diagnostic. The vectors now capture all six decoder errors, a valid
end-of-program jump, empty input and a valid uncached program. Second,
a repeated (derive, field) key can have a cached negative answer. A
zero handle instead describes a miss. The K directory stores one-based
handles for both successful and negative entries. Directory growth
rehashes old entries into fresh storage and preserves typed payload IDs.

The session adapter performs one request at a time. The K cursor orders
dispatch, projection, collection, view changes and window application.
Navigation refusal still requires a journal entry. For a failed Then
the cursor requests the mutation action. A failed Queue records the
stalled head even for index zero. Tests check both paths, accepted paths
with and without projection, cancellation and stale completions.

A malformed-key mutant initially appeared equivalent because lowering
repeats the decoding pass. That reasoning fails for a good prefix followed
by a bad opcode when the output loan is empty. The first pass must reject
the key before the lowerer can request more space. A K test now distinguishes
the two results. A separate mutation removed cycle detection and hung the
sanitizer executable. The first campaign was stopped. The replay now first
demands rejection of a forward link to a terminating frame, then retains
the original self-cycle case.

Further tests cover exact-fit names and keys, the shortest recognized
predicate, a missing component definition, stale frame tags, direct
resource opcodes and mutation defaults. The binding tests check mode
evaluation order before the second pass, authored versus fallback token
text and implicit TextColor resets. Private traces test operation order.
They do not supply proof of a working theme parser or the computed tree.

## Audit rerun

The bytecode directory uses six u32 words per admitted program.
The first four words per program form a dense sequence of offset,
length, step base and step count. The remaining two words per
program form a separate open-addressed index with load at most one
half. A failed decode leaves the dense cursor and hash slot unchanged.
Constant analysis now visits each derive once and resolves cycles
without recursion. A suspended frame resumes after the dependency.
The first failed dependency rejects the current path. The earlier
least-fixed-point loop had to rescan a reversed chain for each link.

The generated audit test measures all three adversarial shapes in
release K. A first pass with 91ed8193 took 31,471 microseconds for
200,000 descending children, 230 microseconds for 20,000 chained
derives and 2,025 microseconds for 50,000 unique inserts. A second
lookup pass checks handles in reverse order. These are observations
on a shared machine. The audit observed 136, 7.4 and 3.4 seconds with
the previous algorithms. Neither run measures a complete projection.
Pairing duplicate view keys and selecting runtime slot overlays can
still be quadratic in the partial projection module.

See [the audit response](AUDIT-RESPONSE.md) and [run evidence](evidence.json)
for the current controls, reference comparisons and counts.
The probes in repro/ establish missing
dependency interfaces. K owns traversal decisions,
binding order, root names and resource selection. The builder still needs
kernel property conversion under theme recording and the snapshot needs
a live StyleTree. Public evaluation and projection remain partial.

## Integrated run with Rust 1.100.1

The unfiltered engine command stopped at E0063 on the missing clipboard
field in the pinned core-link fixture. Its stock control failed at the
same line. The adapter passed 94 engine library tests with 4 ignored,
including both embedded snapshot tests, and all 7 exact-style tests.
The remaining engine integration binaries ran separately with
--no-fail-fast. They passed 156 tests with 2 ignored and failed 4.
All four failures were in the Lean reference oracle. It could not start
Lake. A separate stock oracle run passed 10 and failed those same four
tests. The prebuilt Laser Lean checker ran successfully throughout.
The full driver returned 1. No row claims rung 3.

The 91ed8193 run tested 190 cases. A subsequent replay of the two
changed test suites added one index test and two bytecode tests.
Compiler 335a4d45 ran all 193 cases and 51 targeted mutations in the
default check. The set of 140 Rust vectors stayed byte-identical. Both
targets approved 1,099 sites and kept 696 runtime checks. A clean export
of the group, shared type file and base snapshot 006 verified all seven
sources and their join on both targets. The build used an empty cache,
an absent RUST_TREE and no LANE_ROOT. The full check uses the same
source join because the lead assembles these declarations with siblings.
Shared numeric records cannot perform binding conversion or supply a
computed style tree. The two probes still report LSR0102.

After the integration merge, the repository check hit its 60-second
budget during reference validation. The separate check found no errors
or unchecked references. The unchanged full gate passed on retry in
6.47 seconds, including all 22 budget tests and 2,169 references in 328
LLP documents.

## Shared storage on 3214567e

Both source rows use one imported declaration of each shared record.
The private owner uses the same helpers as the shared tests. An ordinary
combined build lacks the generated Rust host module. Selecting the owner
along with the native build excludes the explicit target flag. The
combined 184-file source with that flag change built and passed the ten
stock vector replays through the generated Rust interface. The lead owns
the combined launch command. See NOTES.md for the exact option.

A clean copy of the eight production inputs, their local dependencies,
the shared providers, base 006 text and JSON, and the Python build driver
verified and built with an empty compiler cache and absent RUST_TREE.
The joined source had 1,254 approved sites and 746 residual checks per
target. The standalone owner had 312 approved and 121 residual sites.
The Wasm tests instantiate the owner from K. The persistent generated
session interface is native only.

A test with 4,097 frames exposed a detached JavaScript DataView after
Wasm arena growth. The harness now obtains a fresh view when reading
the result. The deep test checks a distant binding, a slot at the
outermost link and a maximum-width node ID. Other tests cover short
frame export, an undersized operation loan, zero-valued caller and arm
IDs, interleaved collection links, the list cap, a duplicate region and
failure to apply before publication. The initial sweep accepted removal
of the guard on reading the unpublished dark flag. The replay now reads
that flag before and after publication.

A later sample substituted success after ce_snapshot_pair refused the
second identity insertion. The ordinary storage rarely runs out during
a two-view test. In a separate scratch join, adapter/refusal.py injects
that refusal into the dependency and runs the unchanged owner. One
unpublished pair can remain in scratch. Publication must fail and neither
lookup may expose it. Substituting success at the caller fails on all
three builds. The same fixture runs in the owner's Wasm mutation check.
Mutant outputs have separate directories so concurrently checked copies
cannot overwrite one another's source or module.

## Shared evaluation state

The native adapter now uses the K job stack for the key probe, lookup,
fallback, indexed or foreign steps, execution and completion. The stack
retains its high-water capacity. A returned job frees its position even
on a failed callback. ce_eval_inner suppresses nested reads. A fresh
execution creates its temporary program table on the first derive.
Its two staging arenas grow to the largest requested same-plan index
and hold only borrowed handles. Separate plan and snapshot owners retain
the actual cache entries. The local handles share a u32 ABI. Only Rust
can currently dereference Value and Step. This adds crossings and a
linear zero fill on a first derive. The existing index baseline does
not measure this cost.

The owner replay passed 13 three-arm tests, including stock resource
answers and read opcodes, overlapping jobs, missing and high indices,
and failed reads and writes. The native adapter matched 571 results on
the two embedded fixtures and repeated route boots with the same index.
Skipping evaluation, replacing the lookup with NONE and skipping a run
each produced a stock mismatch. The generated ABI also rejected omitted
and replaced resource, mutation and tail reads. The adapted library
passed 94 cases with four ignored. The first separate comparison failed
with E0463 because its rustc search path listed only rlib output
directories. Using every Cargo artifact directory resolved the failure.

## One candidate for the builder and evaluation

The builder now borrows the K session initialized by the snapshot.
Its evaluation handle 1 addresses the retained CeEvalState in that
same session. The seven expression sites all pass the current leaf,
including the temporary row used to evaluate a key and the caller leaf
used to evaluate a component argument. The Rust slot callback releases
the mutable owner borrow before nested traversal. A K binding decision
selects the trap journal, accepted property and rejected property paths.

The comparison now includes rendered test IDs. It passed 581 checks and
detected both an omitted binding and a substituted unit value in addition
to the three evaluator controls. The 232-file engine join at 03cc742837
built with the owner flag and passed the 13 generated host vectors.
One of 40 mount mutants survived. The reporting command initially failed
on it. The first conjunct of dark() cannot affect the answer because
ce_builder_publish always writes dark zero, matching both constructors.
The combined transcript has 315 refusals and five documented survivors.
Only mount.lsrk changed in this pass.

The published style consumer module now has a CLI graph transaction and
theme table restoration. Neither gives the snapshot a computed node loan
or the token reads of a typed binding. Both probes still fail after
generating the current tree and theme entries together. The core-eval
consumer module offers a resumable evaluator over serialized inputs.
The shared CeDevScope is a handle descriptor. Adapting that module
requires the live plan, value and route projections listed in NOTES.md.

## Repeat measurements with 3214567e

The [repeat](baseline-3214567e.txt) used the same 128-node workload
and compared the output after every pair. The median for 4,000 calls
was 6,448,400 ns in Rust and 37,637,110 ns in K. Writable table sizes
stayed at 11,352 and 1,544 bytes respectively. K took longer in all
ten pairs. Both sets of times varied substantially under shared load.
This measures the index only. It excludes evaluation and the storage of
borrowed values. The earlier baseline is retained separately.

The owner sweep reported one changed comparison on line 266 without
a column. Separate Wasm builds isolated the two operators. Changing
only the tree comparison passed all 13 tests. Changing only the dark
comparison failed laser_test_ce_snapshot_identity. The survival entry
therefore applies only to the first comparison.

The default check used the git hash printed by the sourced compiler,
3214567e, and Exact3 fa6a2bcc. The base 006 copies of text and JSON
match 007 byte for byte. All eight parts and their join passed native64
and wasm32 Lean verification, including a separate build with an absent
Rust tree. The join had 1,312 approved and 764 residual sites per target.
The three-arm replay and Wasm replay each passed 206 cases. All 64
targeted mutations failed, including the eight skipped sets of entries.
The stock harvest matched all 140 committed vectors. A million cases
per generated entry agreed, including 541,214 decoded values, 386,369
lowered programs and 171,652 detected lookups. The stress samples were
97,151 microseconds for 200,000 roots, 288 for 20,000 chained derives
and 6,131 for 50,000 programs under the same shared load.

Compared with the previous evidence, approved sites rose by one each
in code and viewport. No unchanged part lost approvals. The join now
includes the owner and its shared dependencies. The native owner
comparison replayed 13 vectors and rejected ten omitted or substituted
handles. The pair test passed with an injected second insertion refusal
and failed with the success substitution as required. The dependent
passed seven tests. The engine library passed 94 with four ignored,
including both snapshot cases among the passes. Both the full adapter
command and the stock contract target exited 101 at the missing
Links.clipboard field in core-link/tests/fixtures/body.expr line 1.

The 19 other integration targets passed 156, ignored two and failed
four. The stock oracle passed ten and failed those same four with
"lake build: No such file or directory (os error 2)". The failing
names and diagnostics matched in both controls. The default driver
therefore exits 1. Rung 3 remains unclaimed. The missing typed loans,
external evaluation callbacks and style operations in NOTES.md would
still keep mod.rs and builder.rs partial with a green integration run.

The timed repository gate hit ETIMEDOUT twice. Its four components
passed independently, covering seven budget categories, 22 cap cases,
issue formatting and 2,305 references across 337 LLP documents with
zero errors and zero unchecked.

## Round two evidence at 31a620780c

The independent review found no disagreement in the original K.
Five faults escaped the old part replays. The most useful new cases
use an even heap with two common orders, a one-based lookup handle
equal to the row count, a directory length just outside the u32
domain, a zero-length find key, and a diagnostic at a power of ten.
Testing long descending runs alone did not expose the missing child
during sifting. The 18-row example immediately distinguished it.

The reviewer did not finish a cold rebuild. The new checks keep the
small cases in the replay itself. All 160 harvested inputs, including
20 new Rust vectors, regenerated byte for byte. The default replays
now cover 229 tests on each of the optimized, sanitizer, Pilot and
Wasm builds. The generated comparison adds 204 tied buckets against
PlanIndex::new and a million immutable lookup probes. The second
record field is a unique row number. This makes first-match selection
observable even for duplicate names. The malformed derive probe catches
the original Rust panic outside the admitted plan domain. K rejects
the out-of-range body with status 2 and the adapter checks the status.

The entry controls run the unaltered test logic with an omission
selector. Each of 120 single-entry substitutions failed in a fresh
Wasm instance. An initial trial with zero for every entry left one
unobservable omission. Dark preference is always false at this pin.
The final probe returns true for that entry. A second independent check
watches actual generated native calls and substitutes the correct Rust
answer at each of 15 live public methods. Missing calls are detected
even for the constant preference. These methods do not exhaust the
public surface. The callback-driven tree and session paths are open.

Of 80 sampled faults on the two changed test sets, 77 were rejected
by the fast stage. The three index crossover variants also passed the
native tests. Forcing insertion sort retains a performance risk. See
mutation-survivors.tsv for the semantic arguments. The source and
transcript hashes for older samples were recovered from the commits
that recorded them. The five samples at cf6ccc0055 lack a directly
observed compiler pin. Their Update 5 attribution is inferred and
they are excluded from this run's current samples. The sixth unchanged
file, mount, was checked on Update 7 and is also kept historical.

The 31a620780c style provider now has a CLI computed row for direction
and font size. The K-only tree, computed, theme, resolve and relative
consumer module checks. Adding the two snapshot probes separately
still fails with LSR0102. The engine needs property and selection
access, typed tree mutation and ordered names recorded by binding
conversion. The route provider still launches and decodes the router.
K now selects both a visit and the preceding visit on its own stack.
The builder comparison includes a cold 35-item list, the final blog
article and controls that bypass the list cap and replace the visit.

The combined repository gate timed out after 60.03 seconds. Its
unchanged components passed individually with seven budget categories,
22 caps tests, issue formatting and 2,475 references across 337 LLP
documents in 74,412 files with zero errors and zero unchecked.

### Integration at 2eb275736a

The merge left the joined input, vendor hashes and sampled tests
unchanged. The new kernel/style variables entry supplies a recorder
for K measurements and explicit reads. The standard style export
failed at the group inventory with `AssertionError: storage`. Its
ledger contains only the header for twelve assigned paths. For a
diagnostic only, I selected the groups from GROUPS.tsv in order,
used the provider's group_paths on each and passed the resulting
modules to check.production and vendor.module. With tree, computed,
theme, resolve, relative, variables and projection the 4,189-line
module checked with 471 of 1,251 checks deleted. The scratch test
recorded "ink", "paper", "ink" in a two-element buffer. It verified
the two ordered spans and restored state on all three native arms.
This is separate from the snapshot replay and the blocked export.

The builder still calls the typed binding conversion in Rust. The
recorder cannot see the reads inside that call. Passing the final
names back to K would only reproduce the already computed result.
The property row projection still takes a caller-supplied snapshot.
Both probes in repro/ failed with LSR0102 at line 4193. The new
core-eval request 169 defers route projection until requested. The
engine still needs a live provider to construct the reply.

### Final stock comparison

Integration 6af607bf61 left the inputs unchanged. The generated
comparison exercised one million cases per entry. The run included
636,097 valid keys, 541,214 decoded values, 386,369 lowered programs
and 171,652 primary-key finds. The 13 native projection cases rejected
ten changed results or omissions. A refused second pair insert
prevented publication. Replacing the refusal with success failed its
test. The native comparison matched 1,637 observations and rejected
seven changes plus all 15 correct-answer bypasses.

The dependent passed seven cases. The engine library passed 94,
including both snapshot tests, with four ignored. Full and stock
contract builds both failed on the missing clipboard field. The
remaining 19 engine targets passed 156 with four failures and two
ignored. The stock oracle passed ten with the same four failures.
Lake was unavailable for the reference build. The evidence preserves
all four failing Cargo exits and both comparison and suite results.
