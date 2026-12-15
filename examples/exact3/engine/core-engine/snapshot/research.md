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
allocation from hits. PC and full operand words are compared. Directory
identities are canonicalized in first-observed order. Scope handles are
local to a single plan. Derive cache admission is tested separately from
evaluation with private tests for constants, snapshot roots and foreign
plans. No test establishes end-to-end evaluator completeness.

## Ownership and dependencies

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

* base/005 supplies UTF-8 and JSON escaping. num supplies decimal parsing
  and shortest rendering, including normalization of negative zero.
  The change from 004 to 005 updates the Unicode data outside the
  selected validation and quote functions. The upstream evaluator
  also changed marker lookup beyond the selected decoder. The joined
  production SHA-256 stayed identical after both vendor refreshes.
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

The joined production source has 476 distinct declarations. The duplicate
guard runs on every full build. The three eq_at sites all have a length
check and a literal two-byte needle. Primary-key comparisons use an
explicit bounded byte loop. There are no Slice[i64] or arena_new uses.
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

## Results and limitations

The complete differential run at 378c10b8 verified 1,077 sites with
645 residual checks on each target. The 126 Rust vectors and 43 private
tests passed on native -O3, sanitizer with forced checks, Pilot and wasm.
All 38 targeted mutations failed the replay. The separate kmutate campaign
tested 40 faults per implementation. Of 280 faults, 277 were refused.
The three equivalent changes affect the key-length guard, the minimum
suffix after a filter and spare space for an error name. The full
transcript and proofs are in oracle/mutation-results.tsv and
mutation-survivors.tsv. No timeout was counted as a refusal.

Caching keeps lowered instructions in a single heap during construction.
Construction still scans the step directory linearly. Repeated lookup
uses a K hash table. Pairing duplicate view keys can be quadratic.
The only timing claim is the stable adjacency baseline above.

The lead's paint and snapshot assembly verified 1,660 of 2,701 sites on
both targets. The all-group graph failed five cutpoints in the native
owner, listed in NOTES.md. The probes in repro/ establish missing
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

After the full run the supplemental binaries were rerun to retain
portable diagnostics and add the stock oracle comparison. The totals
were unchanged. The final code and snapshot replay checks include
additional refusal assertions for malformed bytecode, invalid handles
and short output buffers. Separate runs of both parts verified these
assertions under all arms and wasm. An isolated build with RUST_TREE
set to an absent path verified all seven sources and their join on both
targets. The repository check passed 22 budget tests, issue formatting
and 1,522 references across 271 LLP documents.
