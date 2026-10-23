# Complete integer-codec branch and real reuse

[confirmed] ccheever, 2026-10-23: requested stronger source correspondence,
complete surrounding branch behavior, and a real reuse/cost trial. This report
extends the [initial numeric pilot](../REPORT.md). It records an isolated
experiment, not a production verifier or an accepted language feature.

## Result

[observed] The complete selected integer branch establishes **G01–G07** under
the explicit [runtime and trust boundary](TRUST.md). The working-tree
[branch run](raw/final-checked/summary.json) passes all positive source variants,
with **198 unchanged input hashes**, **21,632 actual-Pilot/model comparisons**,
and the expected classifications for every source and failure control.

| Goal | What is established |
|---|---|
| G01 | Exact tag and sign-biased big-endian bytes for every i64, including checked arithmetic/casts |
| G02 | Every eight-byte payload's checked intermediate values and decoded integer on the successful cursor domain |
| G03 | Complete selected-branch roundtrip and exact cursor advance |
| G04 | Signed integer order iff lexicographic order of the exact encoded bytes |
| G05 | Bounds safety, input preservation and precise normal/length-overflow/cursor-overflow outcomes |
| G06 | Arbitrary old output-prefix preservation and exact successful append |
| G07 | Zero through seven remaining bytes return None before payload reads or output changes |

[observed] Seventeen proof queries plus eight separate satisfiable-domain
queries support this one dependent claim package. No finite prefix/input-length
sample replaces a universal claim. Host usize64 lengths above Laser's `size`
range are represented as positive values, exposing real checked-overflow
outcomes. Fatal host resource failure has no observable post-abort guarantee.
The proof is conditional on valid storage/access and the host reaching the
specified normal, None or Laser-trap outcome.

[observed] The source parser/checker, complete branch translation, Python model,
primitive contracts and pinned Z3 UNSAT remain trusted. There is no Lean kernel
check or independent proof certificate. The outer heterogeneous traversal,
other enum/tag arms, UTF-8, arbitrary aliases and compiled backend correctness
are outside this result. [PROOFS.md](PROOFS.md) specifies each formula's domain.

## Correspondence and failure controls

[observed] The [bridge](BRIDGE.md) emits the actual typed statement tree; the
independent Pilot oracle evaluates the checked source directly and reads its
stored state before cleanup. It does not consume the IR or Python semantics.
The final corpus has 1,352 cases per admitted variant, including signed extrema,
byte boundaries, deterministic random values, nonempty byte prefixes,
heterogeneous prior Value prefixes, absolute cursors, suffixes and all eight
truncation lengths. Exact status, trap code, cursor, output and input agree.
Spans are retained but not equated across different expression-level reporting
locations; model read/push sequences are not claimed to be public Pilot traces.

[observed] Four positive variants—the original, renaming, safe reassociation
and a redundant guard—retain all seven goals. Twelve admitted incorrect
variants produce actual Pilot differences and failed proof obligations:
guards 7/9, absolute high/loop indices, a cursor-dependent index, wrong byte
order/tag, extra append, wrong multiplier, overflow-sensitive arithmetic,
partial append before a shift trap, and early None. The multiplier-255 case
has both a G05 counterexample and G02 solver unknown; unknown is explicitly
unproved. Two further sources (resetting the output with an unsupported
constructor and an unsupported effect) reject extraction rather than receiving
a theorem. Runtime differences are retained as concrete source examples, not
misrepresented as replays of the solver's exact counterexample model.

[observed] Ten [failure controls](raw/final-checked/failure-controls.json)
exercise missing/malformed goals, unknowns, stale IR, nonvacuity classification,
failed process status and actual stale-source/one-millisecond-timeout/missing-Z3
executions. A missing solver cannot authorize an old report left at the output
path. An additional [populated-output control](raw/postchecks/populated-output.json)
refuses rerunning into the evidence directory and leaves its final report
unchanged. Whole-codec fixtures and actual numeric primitive probes also pass;
the latter allocate no giant lists. The bridge's 16 tests and oracle's nine
tests passed on the frozen implementation.

## Real application reuse and cost

[observed] [The reuse study](REUSE.md) ports the integer gte/lt case of Snapback's
existing ordered-index `scan_range`. Its frozen original Rust implementation
produces 108 fixtures. The port has an explicitly different integer wire tag;
it is neither a production migration nor verification of all Snapback bounds.
Both proof routes establish the same interval-existence and membership claims
for every i64 bound/key and arbitrary encoded prefix and row suffix within
host capacity. Shared structural lexicographic and suffix-loop obligations
are checked; no sampled suffix bound replaces induction.

[observed] Direct caller proofs expand the complete source encoder's order
terms. Reuse consumes its currently proved G04 law, with G01/G06 shared by
both routes. Eight paired trials include three original seeds, three admitted
caller edits and two library edits. The study charges source extraction,
typechecking, actual Pilot fixtures, fresh builds, full library reproving and
fresh-process caller checking, retaining failures and repairs. Current measured
times and all source hashes are in REUSE.md's definitive matrix. No source or
tool change is authorized by a cache entry with an old digest.

[observed] The prepublication branch matrix cost **290.275 s wall**, across 58
commands and 263.144 s summed child CPU on a shared machine. Its baseline proof
process took **19.611 s**, of which 5.935 s was solver-query time; peak proof
process RSS was 139,214,848 bytes. It is misleading to report only the solver
fraction as total verification cost. Resource contention and fresh process
startup limit comparisons between different runs.

[observed] Development costs are preserved. The initial proof implementation
spent 177.292 s over six recorded development processes, including expensive
symbolic pretty-printing that was repaired. The bridge/oracle records 704.504 s
from its prospective start to its final check. Those overlapping elapsed
intervals are not additive labor estimates. The first integrated run had a
mistyped mutation, an unsupported mutation incorrectly expected to reach the
solver, a timeout incorrectly expected to be a counterexample, and input
drift. The next run retained correct results but also detected orchestration
and unrelated-consumer input drift. Both are retained as superseded evidence.
The final branch manifest scopes its actual dependencies; the independently
measured reuse matrix owns a separate dependency manifest.

## Review and completion audit

[observed] Independent Codex and Grok review requests used the same frozen
initial packet, with no cross-family review sharing. Received artifacts and
launch provenance are under `raw/review-*`. Codex found consumer false positives
from shadowed bindings, skipped short-circuit effects, nested returns and
duplicate Option selectors; author self-audit also found an empty-suffix error.
These failures show why agreement between direct/reuse routes is not an
independent check of their shared consumer interpreter.

[observed] The consumer now deliberately rejects explicit returns, shadowed or
duplicate binders, unsupported aliases/composite collection initializers and
noncanonical Option matches. It handles short-circuit effects and empty suffix
lengths. The last repair requires exactly one Some(tuple) and one None arm and
selects exactly one body. A valid early-return edit is honestly unsupported;
the third positive maintenance edit reverses the final conditional. Three
repair rounds are retained; no general source-interpreter expansion is implied.

[observed] Final review disposition, source bindings and repository-gate results
are recorded in the [completion audit](AUDIT.md). The document remains Draft;
completion of this scoped experiment is not human ratification of new language
semantics or a general verifier.

[observed] Grok's initial review returned CHANGES. Its shift claim was disproved
against the installed Z3 binding (`>>` emits arithmetic `bvashr`); its capacity
comment prompted an explicit distinction between the internal pre-abort ghost
checkpoint and observable runtime postconditions. The
[author disposition](raw/review-1/disposition.md) preserves both the received
verdict and the probe. Grok's later review returned READY on the same packet
where Codex found duplicate Option arms, so the result was not unanimous
validation. The final narrowing is separately covered by
[Codex's bounded repair validation](raw/review-4/codex.md). Reviews are evidence,
not human acceptance or a replacement for the proof's stated assumptions.

[observed] The two received Grok calls report 141,771 and 109,610 total tokens
(including cached/reasoning counts), taking 1,007.931 s and 978.093 s elapsed.
They overlap other work and each other. A goal-service checkpoint before
publication reports 1,666,070 aggregate tokens and 2,696 s; its
[scope label](raw/publication-gates/goal-cost-checkpoint.json) expressly avoids
assuming inclusion of external CLI usage, route attribution or billing.
These partial resource observations do not establish human-hours, dollars,
or a total-cost winner. Review and repair remain material costs of this result.

## Recommended next work

[inferred] Keep this complete integer proof as the baseline. Next tackle the
variable-length string codec: it adds loop invariants, malformed input, UTF-8
and buffer behavior. Reuse its laws in a second real consumer while measuring
authoring, review and repair effort prospectively. Promote only recurring
obligations into library contracts or proof annotations. These results support
reusable laws and explicit outcome/source models; they do not yet establish
total engineering savings or justify a broad refinement language.

## Clean publication validation

[observed] Delivery is isolated on `codex/verification-cost-study-20261023`,
based on commit `9c2e7fd16ec3ff7315d693bdd8b3cb439cb095ba`. The original
shared workspace and its unrelated edits are preserved. `origin/main` had
advanced 112 commits at publication preparation; this research branch records
the tested base rather than claiming validation against that newer runtime.

[observed] The definitive [clean branch run](raw/publication/summary.json)
passes with 196 unchanged inputs, all seven original goals, eight satisfiable
domains, 21632 actual-Pilot/model comparisons over 16 admitted variants,
and all eighteen source variants plus ten failure controls. It took 321.839 s including
fresh bridge/oracle builds. The [clean reuse run](reuse/raw/publication/summary.json)
passes sixteen caller proofs, seventeen controls and 108 original-source
fixtures per trial, with unchanged dependencies. Shared-machine timings are
reported separately in REUSE.md; neither historical run is silently replaced.

[observed] Fresh `cargo build --workspace`, `cargo test --workspace`, sixteen
bridge tests and nine oracle tests pass on the clean delivery source. The
repository gate and final hash audit are retained under `raw/publication-gates/`.
Reproduction commands use the pinned isolated Python/Z3 environment and new
output directories:

```text
python experiments/0002.000-verification/complete/run.py --output /tmp/new-codec-evidence
python experiments/0002.000-verification/complete/reuse/run.py --output /tmp/new-reuse-evidence
```

[observed] `python` above must provide `z3-solver==4.15.3.0` (library4.15.3).
The standalone Rust crates build from local workspace crates and add no
production external dependency. Historical artifacts contain their original
absolute source paths; fresh extraction binds the current checkout.
