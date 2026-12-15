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

* base/004 supplies UTF-8 and JSON escaping. num supplies decimal parsing
  and shortest rendering, including normalization of negative zero.
* engine/core-eval supplies instruction decoding and lowering. K uses
  two-word executable records. Only the integration layer needs the
  evaluator's native function pointers. Its public handler tables can
  reify the tags for cached step arrays.
* plan/analysis supplies viewport fields and defaults. Its vendored plan
  reader supplies counted-value and UTF-8 checks. A reduced plan directory
  preserves the original column numbers and strides.
* Local K work includes stable child grouping, an open-addressed first-hit
  table, the empty/sentinel convention for handles, the frame walk, scope
  resolution and explicit landing acknowledgements. The caller interns
  opaque values and names. No platform transcendental operation is used.

## Evidence limits

The adapter preserves the original tests, copies the engine into scratch
and replaces selected bodies at runtime. The stock and adapted Cargo
builds use distinct target directories so a warm artifact cannot silently
select a different engine. The adapter still has to materialize Rust
collections for untouched consumers. Host delivery, style application and
retained session ownership need a coherent engine-wide interface. Testing
a decision in isolation cannot justify credit for those operations. The
engine contract test fails to compile on the reference pin with the same
missing Links.clipboard field seen with K. The library and real dependent
are run separately even after that failure.

## Final measurements and misses

The combined run at 378c10b8 verified 941 sites and retained checks at
554 sites on each target. The 114 Rust vectors and 22 private checks
passed under native -O3, sanitizer with forced checks, Pilot and Node
wasm32. All 23 targeted mutations were refused. The automatic sample
rejected 87 of 88 faults. The one survivor changes the early bound
on a decimal length. Equality with the entire input length is already
greater than the remaining key bytes. Both paths reject it. See
[mutation-survivors.tsv](mutation-survivors.tsv) for that case.

The first automatic sample exposed missed equality boundaries, a predicate
return, queue corruption, a tab boundary, absent frame capacity and a
truncated viewport field. Additional adversarial inputs and refusal tests
now reject those changes. The automatic sample is bounded. It is not an
exhaustive mutation score. Both the bytecode and scope APIs exercise plan
handles, which do not prove allocation safety in a live engine.

Keeping the loaded instructions in one heap reduced repeat lowering to
a directory lookup. This implementation scans that directory linearly,
and duplicate view pairing can be quadratic. Neither path has a timing
claim. In the baseline, Rust and K used different storage layouts and
both reused their allocations. The measurements concern the index only.
The K implementation's lower table storage came with higher elapsed
time on every recorded pair.

The lead's concatenator found a name clash between the paint search
and the evaluator lowering routine. The three fragments in support/ are
deterministically selected from unchanged vendor copies, including
snapshot-scoped evaluator names. The driver checks them against those
copies. Shared integer layouts are included once. The current lead join
already supplies the same base UTF-8 functions as the standalone join.
With paint and snapshot together, Lean verifies 1,524 of 2,474 sites on
both targets. A control join excluding snapshot still fails on the same
five native cutpoints as the full graph.

## Integrated rerun

The final adapter passed 94 engine library tests with four ignored by the
Rust suite and all seven exact-style tests. The complete engine command
and stock contract control both exited 101 with E0063 at the first line
of core-link/tests/fixtures/body.expr. The driver consequently exited 1.
The separate K-only check ran with a nonexistent RUST_TREE and passed
for both targets. npm run check passed all 22 budget tests, the issue
format check and the LLP scan with 1,499 references checked.

A separate scratch diagnostic accidentally imported an obsolete local
dependency selector and reported unknown pa_zero and pa_value_bytes.
Running the checked-in driver, which resolves imports from oracle/,
included both declarations. This failure did not require a compiler
change.
