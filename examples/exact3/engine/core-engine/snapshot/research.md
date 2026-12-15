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
