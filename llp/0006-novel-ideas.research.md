<a id="llp-0006-novel-ideas-for-fire"></a>

# LLP 0006: Novel ideas for Laser

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Sunfish, Pilot, Interop
**Author:** Codex (requested by ccheever)
**Date:** 2026-10-20
**Revision:** Codex, 2026-10-21 (Pacific), integrated-plan review follow-up and learnability pilot synthesis; candidate semantics remain Draft.
**Related:** LLP 0000.000, LLP 0001, LLP 0001.000, LLP 0001.001, LLP 0001.002, LLP 0001.003, LLP 0001.004, LLP 0002, LLP 0003, LLP 0004, LLP 0005

## Summary

[confirmed] ccheever, 2026-10-20: asked for novel ideas that could unlock large
benefits in correctness, performance, authoring speed, compilation speed, or
other areas, then requested a master LLP and a sub-LLP for each of the seven
ideas discussed. This authorizes the research and proposal documents. It does
not select an implementation project or accept any proposed semantics.

[inferred] The common opportunity is to make changes and their consequences
explicit enough for the toolchain to help: which facts a mutation invalidates,
which computations need updating, which context an implementation needs, which
behaviors an edit changes, and which optimization work will remain useful.
Laser's proposed ownership, effects, query service, and Pilot supply potential
foundations, but none of these outcomes follows automatically from them.

[inferred] "Novel" names this collection of proposals for Laser, not a claim
of invention or absence of prior art. The cited research establishes several
ingredients. The proposed combinations, ergonomics, and payoff on exact2 and
snapback4 remain hypotheses. The collection has grown beyond the original
seven children; reviews, incumbent experiments, and status changes are recorded
in [LLP 0006.024](0006.024-novel-ideas-triage.decision.md). Those are not Laser
compiler benchmarks or an implementation assignment.

[inferred] Read the proposal tables below as the ideas originally investigated,
with the triage and each result section supplying their current disposition.
For incorporated candidate behavior, use the covering
[language](0001.002-fire-language.spec.md),
[toolchain](0001.003-fire-toolchain.spec.md), and
[target](0001.004-fire-targets-interop-and-migration.spec.md) specs. The
integrated-plan revision reconciles those rules; an older proposal does not
silently reinstate withdrawn enumeration, solved storage, general fuel, or
spec-determined regeneration. Research candidates are not all M0 requirements.

## Proved bulk derivations — 2026-11-09

[confirmed] ccheever, 2026-11-09: asked for an idea in this project's
direction for a language that is formally verified, fast to compile, fast
to run and uses GPUs, with an opening against Rust, then asked for it as
an LLP.

[observed] [LLP 0006.043](0006.043-proved-bulk-derivations.rfc.md) is the
Draft RFC. It develops [candidate 141](#141150-performance-properties-beyond-equivalent-function-variants)
and P-F-04's bulk forms: the serial fold stays the definition, an agent
derives a bulk form and proves it equal, proved operator laws license any
reduction tree, and integer kernels of that kind run on a GPU with results
equal to the CPU's by theorem. One independent review (GPT, 2026-11-09)
is recorded and dispositioned in its §9; the revised RFC scopes the work
to a library experiment first, starting with JSON stage 1. It is reached
from here and is not linked in `llp/current/`, which is at its cap of 15.
It allocates no work by itself; ccheever then asked for its plan to be
driven, and [LLP 0006.043.000](0006.043.000-derivation-program.plan.md)
is that program's plan and record. The RFC was reconciled with LLP 0010,
its covering document, on the same day.

## Language learnability and continuous construction — 2026-10-20

[confirmed] ccheever, 2026-10-20: asked whether Laser could be optimized for
living in an LLM's weights and for mental execution and generation, then
requested individual LLPs and deeper exploration of all six ideas discussed.
During the work, ccheever asked whether Jev could decide construction moves
continuously instead of waiting for one long model response. The documents
below capture the six ideas and that interaction variant.

[observed] Five new Draft RFCs and an extension to the existing construction
RFC cover the request. Each individually examines primary evidence, a concrete
mechanism, existing Laser coverage, counterarguments, controlled experiments,
and conditions for rejecting or narrowing the idea. The initial work was
literature and design analysis. A subsequent user-authorized
[experiment round](../experiments/0006-learnability/REPORT.md) completed on
2026-10-21: 124 paired task/arm trials across two unchanged model families,
21 actual Rust boundary checks, and 24 deterministic editor sequences.
Each of the six RFCs now records its evidence and remaining experiments.
No model was trained and no Laser compiler or usability improvement is claimed.
The proposals remain Draft and have not received human ratification.

| Conversation idea | Individual exploration | Main finding from deeper analysis |
|---|---|---|
| 1. Make the interpreter easy to learn | [0006.036 — Learnable execution semantics](0006.036-learnable-execution-semantics.rfc.md) | Teach transitions and repairs, then test novel compositions; syntax fluency and trace prediction are insufficient measures of reliable implementation |
| 2. Reduce hidden state | [0006.037 — Local reasoning boundaries](0006.037-local-reasoning-boundaries.rfc.md) | Connect seven mechanisms for successful reasoning, test feature interactions, and separate better interfaces from better retrieval; types alone cannot recover missing intent |
| 3. Put constraints before choices | [0006.038 — Generation-ordered syntax](0006.038-generation-ordered-syntax.rfc.md) | Context order and infilling may capture the benefit without changing source grammar |
| 4. Choose checked construction moves | [0006.029 — Compiler-guided construction](0006.029-compiler-guided-construction.rfc.md#deeper-investigation--2026-10-20) | Test meaningful batched moves and continuous feedback; incomplete constrainers and model latency can defeat the expected gain |
| 5. Add useful redundancy | [0006.039 — Error-detecting redundancy](0006.039-error-detecting-redundancy.rfc.md) | Distinct types can reject mismatches; argument labels and repeated generated assertions have weaker guarantees |
| 6. Co-design language and model | [0006.040 — Language and model co-design](0006.040-language-model-codesign.rfc.md) | Hold semantics, APIs, training investment, and oracles constant in separate comparisons before attributing a win to the language |

### Pilot findings and next experiments — 2026-10-21

[observed] The [frozen protocol](../experiments/0006-learnability/PLAN.md)
used 20 task templates: eight semantics tasks, six boundary tasks, and six
construction tasks. Crossing these with their respective arms and two model
families produced 124 trials and 126 model calls, including two repair calls.
These are paired comparisons on shared tasks, not 124 independent tasks.
The [report](../experiments/0006-learnability/REPORT.md) preserves the arm-level
counts, timings, raw responses, frozen source, and separate mechanism checks.

| Proposal | Observed pilot result | Next discriminating experiment [inferred] |
|---|---|---|
| [Learnable semantics](0006.036-learnable-execution-semantics.rfc.md#experimental-evidence--2026-10-21) | Worked traces tied the familiar baseline on strict acceptance in both models; no weights changed | Harder unseen compositions and repeated generation/repair trials with equally controlled response format; then a separate matched-compute training comparison |
| [Local reasoning](0006.037-local-reasoning-boundaries.rfc.md#experimental-evidence--2026-10-21) | All context arms reached full behavioral correctness after post-hoc format extraction; the context difference was small | Larger contexts, required expansion, stale packets, and actual interface differences; include preparation and maintenance cost |
| [Generation order](0006.038-generation-ordered-syntax.rfc.md#experimental-evidence--2026-10-21) | Moving constraints before or after a task tied every paired strict outcome; source grammar was unchanged | Compare open-ended generation with equivalent source trees, typed context, and an infilling baseline |
| [Checked construction / Jev](0006.029-compiler-guided-construction.rfc.md#experimental-evidence--2026-10-21) | Both arms completed all six tasks per model; every accepted edit was already complete, and batch medians were higher | Multi-step edits with a scheduled requirement correction; measure useful partial progress, stale work, and final accepted behavior before adding a specialist builder |
| [Error-detecting redundancy](0006.039-error-detecting-redundancy.rfc.md#experimental-evidence--2026-10-21) | Rust rejected specified cross-domain mismatches; same-domain swaps and stale nominal tokens still needed behavioral checks | Agent authoring and repair with real nominal distinctions; measure bypasses, conversion maintenance, and runtime/ABI cost |
| [Language/model co-design](0006.040-language-model-codesign.rfc.md#experimental-evidence--2026-10-21) | Equivalent familiar and unfamiliar encodings produced no reliable winner; no training or tokenizer change ran | A larger untouched generation/repair/change cohort before selecting an encoding or curriculum for training |

[observed] Of 22 failed one-shot trials, 21 contained correct terminal JSON
preceded by prose. The separately labeled
[post-hoc extraction](../experiments/0006-learnability/raw/cohort-1/format-sensitivity.json)
retains that answer without changing values; it does not replace the primary
strict scores. One sample per task/arm/model, small tasks, the resulting ceiling,
and remote-service timing prevent a reliable comparison of the six mechanisms.
There was no Laser compiler, real repository editing, model training, or live
user-steering study. Failure to establish a benefit here does not reject a
proposal's broader hypothesis.

[observed] The [review record](../experiments/0006-learnability/reviews/REVIEW.md)
distinguishes completed subject trials from incomplete review coverage. All
124 original outcomes replayed through 942 audit checks. Subsequent harness
corrections passed 49 offline fault-injection controls without changing those
outcomes. Codex supplied instrument and correction reviews; Grok review calls
timed out without a verdict. The planned second-family code review remains
missing, and no review or pilot result constitutes human acceptance of an LLP.

[inferred] First improve the tasks and control response format, then compare
the mechanisms on harder generation, repair, and requirement changes. Keep
targeted nominal distinctions and revision-checked edits as demonstrated
prototype mechanisms with bounded guarantees. Defer grammar selection, model
training, and a planner/specialist architecture until the corresponding
comparison can distinguish them. This is a proposed research ordering, not an
implementation selection or change to the earlier portfolio.

[inferred] All six use the [agent priorities](0000.000-fire-goals.principles.md#1-extremely-agent-native):
reasoning success and elapsed time precede token minimization. Compare complete
generation, repair, and subsequent requirement changes with independent
acceptance evidence. Separate unchanged-model context improvements from actual
parameter updates, useful partial progress from complete behavior, and a smaller
model's training advantage from a language advantage. Small proposed pilots
identify effects to investigate; they do not establish universal superiority.

[observed] To keep the current overlay at 15 documents, the five new RFC links
replace the individual links for
[game/engine workloads](0001.006-game-and-engine-workloads.rfc.md),
[consumer apps/interview](0001.011-consumer-apps-and-interview.research.md),
[AOT TypeScript](0001.012-aot-typescript-runtime.rfc.md),
[GPU computation](0001.013-gpu-parallel-computation.rfc.md), and
[version-control workloads](0001.014-version-control-workloads.rfc.md).
Their documents and statuses are preserved. The expanded construction RFC
remains reachable through this current index. No new gate, registry, training
service, or implementation assignment is added.

## Top-ten RFCs and portfolio review — 2026-10-20

[confirmed] ccheever, 2026-10-20: requested individual RFCs or research LLPs
for the ten finalists below, followed by a panel choosing which to try to fold
into Laser. This authorizes the proposals and external model reviews. It does
not ratify them or assign their experiments.

| Original rank | Candidate | Proposal |
|---|---|---|
| 1 | 011 | [Protocol-checked components — LLP 0006.025](0006.025-protocol-checked-components.rfc.md) |
| 2 | 041 | [Information-flow control — LLP 0006.026](0006.026-information-flow-control.rfc.md) |
| 3 | 061 | [Composable resource admission — LLP 0006.027](0006.027-composable-resource-admission.rfc.md) |
| 4 | 021 | [Honest cancellation outcomes — LLP 0006.028](0006.028-honest-cancellation-outcomes.rfc.md) |
| 5 | 161 | [Compiler-guided construction — LLP 0006.029](0006.029-compiler-guided-construction.rfc.md) |
| 6 | 241 | [Checked component placement — LLP 0006.030](0006.030-checked-component-placement.rfc.md) |
| 7 | 101 | [Crash-safe durable state — LLP 0006.031](0006.031-crash-safe-durable-state.rfc.md) |
| 8 | 031 | [Execution-context and lock checking — LLP 0006.032](0006.032-execution-context-and-lock-checking.rfc.md) |
| 9 | 081 | [Device-memory ownership — LLP 0006.033](0006.033-device-memory-ownership.rfc.md) |
| 10 | 071 | [Hibernatable tasks — LLP 0006.034](0006.034-hibernatable-tasks.rfc.md) |

[observed] Each Draft separates the proposed guarantee, existing coverage,
candidate mechanism, library alternative, first experiment, and rejection
conditions. The [frozen panel packet](reviews/0006-top-ten.panel-input.md)
contains all ten RFCs and the same current-spec excerpts for every reviewer.
The [portfolio decision](0006.035-top-ten-portfolio.decision.md) records the
selection, amendment map, ordered experiments, and actual independent
[Astra](reviews/0006-top-ten.astra.md), [Fable](reviews/0006-top-ten.fable.md),
and [Grok](reviews/0006-top-ten.grok.md) reviews. Optional Muse was unavailable
and supplied no review.

[inferred] Select honest cancellation outcomes, ownership-preserving resource
transitions, and retirement-aware admission contracts for the next Draft
integration; keep explicit component-boundary eligibility in interop tooling.
Information-flow control is the leading ambitious research bet. Construction
guidance and hibernation retain conditional experiments, with the panel's
disagreements preserved. Native lock/device machinery and a crash verifier
need a demonstrated gap beyond the proposed library contracts. The original
ranking below is the pre-panel research ranking, not an implementation order.

[inferred] This index represents the collection in the 15-document current
overlay. The completed child drafts retain their own paths and remain reachable
above. The already-integrated authority-manifest proposal remains linked in
the earlier collection and governing specs; its individual current link makes
room for this portfolio. No document status changes with the overlay selection.

[confirmed] ccheever, 2026-10-21: asked that the proposals the corpus had
decided to include be folded into the language design. [observed] The four
amendments the portfolio decision selected were applied to the covering specs
the same day; the [application record](0006.035-top-ten-portfolio.decision.md#applied--2026-10-21)
names each destination. The [v0 specification](0001.018-laser-v0-implementation.spec.md)
selects what the first implementation builds from the whole corpus, including
these amendments; it folds in no learnability mechanism, because their pilots
selected none. To make room for it, the current link to
[0006.036](0006.036-learnable-execution-semantics.rfc.md) was removed; the
document and its status are unchanged and remain reachable above.

## Method and governing context

[observed] This collection builds on the current language and toolchain
drafts, the schema and tuned-variant RFCs, and the two-product inventory. The
initial discussion consulted primary sources on state reasoning, incremental
computation, typed holes, differential verification, incremental optimization,
data-structure synthesis, and batched fetching. Each child identifies its own
sources and distinguishes their findings from the Laser proposal.

[inferred] The scope and constraints come from
[LLP 0000.000#tradeoffs-and-evaluation](0000.000-fire-goals.principles.md#tradeoffs-and-evaluation),
[LLP 0001#part-2-design-principles](0001-fire-language-design.rfc.md#part-2-design-principles),
[LLP 0001#84-definition-of-success](0001-fire-language-design.rfc.md#84-definition-of-success),
and [LLP 0002#a3-the-compiler](0002-lean-verification.rfc.md#a3-the-compiler).
Repository limits remain in [RULES](../rules/RULES.md) and
[NOT-DOING](../rules/NOT-DOING.md). Foundation remains empty; the governing
language documents are in-flight proposals, not implemented constraints.

## Findings: the seven proposals

[inferred] Each row names a distinct experiment. The children contain the
mechanism, example, relation to existing design, evidence limits, and a way to
reject or narrow the idea.

| Sub-LLP | Proposed mechanism | Potential benefit | First useful experiment |
|---|---|---|---|
| [0006.000: State-dependent facts](0006.000-state-dependent-facts.rfc.md) | Bind a checked fact to the value, identity, and state version that justify it | Catch stale assumptions; reuse validation while dependencies remain valid | Checked collection positions across mutation and suspension |
| [0006.001: Automatic incremental computation](0006.001-automatic-incremental-computation.rfc.md) | Derive maintenance of a result from changes to its inputs | Avoid repeated work in application models and compiler analyses | A keyed collection projection and aggregate with a full-recompute oracle |
| [0006.002: Typed implementation tasks](0006.002-typed-implementation-tasks.rfc.md) | Turn an explicit missing body into a compiler-prepared task with constraints and evidence | Reduce agent context costs, invented APIs, and repair turns | Fill bounded function bodies using the same model with and without compiler-selected context |
| [0006.003: Behavioral change contracts](0006.003-behavioral-change-contracts.rfc.md) | Search for distinguishing executions and state the differences an edit permits | Make behavior reviewable and constrain unintended changes | Compare two codecs, then two subscription state machines, using minimized witnesses |
| [0006.004: Edit-aware optimization](0006.004-edit-aware-optimization.rfc.md) | Include expected invalidation work in specialization and inlining decisions | Shorter complete development loops while retaining runtime performance | Replay held-out edit sequences under several optimization policies |
| [0006.005: Data representation search](0006.005-data-representation-search.rfc.md) | Search over private storage and all its operations under one logical model | Improve locality, indexing, and update algorithms with checked invariants | A private subscription or keyed-record collection with mixed reads and updates |
| [0006.006: Planned remote effects](0006.006-planned-remote-effects.rfc.md) | Execute declared independent reads through an inspectable request plan | Deduplicate, batch, and overlap remote work safely | Multiple reads through one snapshot-scoped fake capability |

## Additional proposals (Claude, Fable 5.1)

[confirmed] ccheever, 2026-10-20: asked Claude to add its own ideas as
sub-LLPs under this document, or to add its thoughts to the children above
where the ideas overlap. Overlapping thoughts are appended, attributed and
dated, to [0006.002](0006.002-typed-implementation-tasks.rfc.md),
[0006.003](0006.003-behavioral-change-contracts.rfc.md),
[0006.004](0006.004-edit-aware-optimization.rfc.md), and
[0006.005](0006.005-data-representation-search.rfc.md). The remaining ideas
are the children below.

[inferred] Their common thread differs from the one above. They draw
consequences from two premises the drafts already hold: no human reads Laser
source, and a run under fakes replays exactly. If humans review only tests,
contracts, and manifests, the toolchain must measure how much those constrain
(0006.009), derive authority footprints against independent approvals (0006.011), produce
the review surface itself (the thoughts under 0006.003), and may treat bodies
as derived artifacts (0006.014). If every run replays, schedules can be
enumerated from the effect row (0006.007), causes can be queried rather than
reconstructed (0006.008), and work can be counted identically on every target
(0006.013).

| Sub-LLP | Proposed mechanism | Potential benefit | First useful experiment |
|---|---|---|---|
| [0006.007: Effect-derived adversarial schedules](0006.007-effect-derived-adversarial-schedules.rfc.md) | Enumerate completion orders and failure injections at the capability calls a signature exposes, within a declared bound | Find async defects scripted tests miss; the language's own invariants are checked on every schedule | The M0 subscription slice against its scripted tests, with seeded defects |
| [0006.008: Trace provenance queries](0006.008-trace-provenance-queries.rfc.md) | Answer why a value, event, or absence occurred, from a replayed deterministic run | Fewer repair turns on failing tests | M1 repair tasks with and without provenance answers |
| [0006.009: Spec strength and the unobserved surface](0006.009-spec-strength-and-unobserved-surface.rfc.md) | Substitute type-directed trivial bodies and report which tests still pass; list what no test observes | Make weak tests visible to the humans who rely on them | M0 and `key.rs` suites against deliberately weakened ones |
| [0006.010: Shadow oracles and the evidence ledger](0006.010-shadow-oracles-and-the-evidence-ledger.rfc.md) | Declare an item's incumbent, generate the adapter, compare continuously, and record per-item evidence | Migration progress and unverified residue become queries | The three M0 translation probes through generated shims |
| [0006.011: Capability security and derived authority manifests](0006.011-derived-authority-manifests.rfc.md) | Check authority flow and delegation; enforce dynamic resource bounds; compare derived footprints with application-approved ceilings | Contain compromised dependencies with explicit runtime costs; deriving never widens authority | Pure decoder, directory reader, and exact2 RealWorld module; adversarial changes and equivalent-policy performance controls |
| [0006.012: Frozen-heap snapshots](0006.012-frozen-heap-snapshots.rfc.md) | A stable layout for `Shared` payloads that maps, embeds, and transfers without decoding | Startup time and zero-copy sharing; the carrier for build-time evaluation | One constant structure per product, native and web |
| [0006.013: Evaluation budgets as a portable contract](0006.013-evaluation-budgets-as-a-portable-contract.rfc.md) | Logical step, allocation, and depth limits counted identically on every target | One meter for both products and a testable performance contract | A snapback4 metered path and an exact2 bounded path across targets |
| [0006.014: Regenerate, don't maintain](0006.014-regenerate-dont-maintain.rfc.md) | Hash the spec unit; treat bodies as derived artifacts regenerated on spec or toolchain change and accepted by the oracle | Maintenance and pre-1.0 instability become spec maintenance | Regenerate M0 and `key.rs` bodies, then apply a spec change and a syntax change |
| [0006.015: Latent wins in the existing design](0006.015-latent-wins-in-the-existing-design.research.md) | Seven consequences the drafts already imply, from checked claims to sound test caching | Modest gains with no new semantics | Fold selected items into their covering specs |

[inferred] Suggested order among these: 0006.009 and 0006.007 fit inside the
planned M0 and M1 experiments and attack measured costs; 0006.010 decides
whether M5 is reachable at the inventory's volume; 0006.012, 0006.013, and
0006.014 need a working Pilot. 0006.014 is the long bet and depends on
0006.009 holding up.

[inferred] Working set: this index and the triage keep all children reachable
without requiring a current link per experiment. `llp/current/` selects the
active reading set under its fifteen-link cap; removing a link neither deletes
the document nor changes its recorded status. Do not expand the cap merely
because the research corpus grows.

## Additional proposals (Muse Code, muse-wonder-full-1.0)

[confirmed] ccheever, 2026-10-20: asked whether anything could be added to
this collection that unlocks something powerful, then requested sub-LLPs for
the four proposals below. This authorizes the proposal documents. It does
not select an implementation project or accept any proposed semantics.

[inferred] Their common thread differs from both sets above. The first seven
make the consequences of a change explicit; the next nine draw consequences
from no human reading source and every run replaying under fakes. All
sixteen assume one deterministic process under test. These four address what
that assumption excludes — the process stops, the process is replicated, the
process is deployed — plus one reversal inside it: crash and partition
schedules test the durability and convergence claims product libraries make
for themselves (0006.016); replay capsules bring a deployed failure back
under fakes so the replay tools apply to it (0006.018); solved storage moves
the declaration-form and storage-policy choice from the author to the
toolchain wherever the choice is unobservable (0006.017); and a
spec-addressed body store makes a recurring spec unit cheap the second time
it occurs (0006.019). None moves replica consistency, durability, or
ordering into the language, which
[LLP 0001.002 §15](0001.002-fire-language.spec.md#15-determinism) keeps in
product libraries.

| Sub-LLP | Proposed mechanism | Potential benefit | First useful experiment |
|---|---|---|---|
| [0006.016: Crash and partition schedules](0006.016-crash-and-partition-schedules.rfc.md) | Extend schedule enumeration to crash-and-restart at durable-write boundaries and drop, duplicate, and partition between components, against invariants the library states | Find durability and convergence defects scripted fault tests miss, without language-level consistency semantics | The snapback4 partition log: append, acknowledge, replay, with seeded durability defects |
| [0006.017: Solved storage](0006.017-solved-storage.rfc.md) | Author states observable sharing intent; the toolchain solves the cheapest legal form and policy for private items, writes it back, and reports the blocking fact for anything cheaper | Portable-profile authoring ease with systems-profile representation; fewer policy repair turns | A third, solved arm in the M1 application-slice comparison the language draft already defines |
| [0006.018: Production replay capsules](0006.018-production-replay-capsules.rfc.md) | Record capability observations in compiled targets into a bounded capsule — revision plus replay script — emitted on failure and replayed in Pilot | Deployed failures become deterministic, queryable test cases instead of log archaeology | One exact2 data-module fetch path with induced failures the fakes never scripted |
| [0006.019: Spec-addressed body store](0006.019-spec-addressed-body-store.rfc.md) | Key accepted bodies by spec-unit hash in Sunfish; a typed task reuses a hit only after local rechecking and oracle acceptance, gated on spec strength | Recurring spec units stop re-spending full generation cost; the corpus compounds against the training-data problem | Count spec-unit hash collisions across both products before building anything |

[inferred] Suggested order among these: 0006.017 is the cheapest to test,
because it is one more arm in an experiment the language draft already
defines; 0006.016 follows 0006.007 once storage and network fakes exist;
0006.018 needs a compiled target worth deploying; 0006.019 is downstream of
0006.009 and 0006.014, and its first step is a measurement that may end it.
0006.017 is also the only one of the four that revises an existing draft
decision — who chooses resolved storage — rather than extending the
toolchain around the drafts as they stand.

[inferred] Working set: these children are indexed here and are not linked
individually into `llp/current/`, for the same reason as the nine above them.
The fifteen-document cap is consumed; linking any of them displaces a core
document or one of the first seven children, which remains a human's choice.

## Additional proposals (Grok 4.7)

[confirmed] ccheever, 2026-10-20: asked for further ideas to add to this set
that could unlock large wins. This authorizes the four proposal documents
below. It does not select an implementation project or accept any proposed
semantics.

[inferred] The trace and the cache key are already facts the toolchain drafts
define. These four use them harder. Lockstep runs one test's trace on two
targets and treats a portable mismatch as a compiler defect, which is the
failure both products already paid for when they held two evaluators equal
(0006.020). Transcripts freeze that projection as the acceptance oracle, so
the half of the migration that is tests can be recorded rather than
translated, and can outlive the incumbent (0006.021). Disjoint cones turn
Sunfish's keys into an integration rule, so concurrent edits rerun only their
overlap (0006.022). Derived cost shapes walk the same IR and report when an
edit makes work grow with an input, including a capability call inside a
loop (0006.023). None of them adds a semantic model. Storage solving,
production capsules, and the body store are already 0006.017, 0006.018, and
0006.019. A manual comparison of memory policies remains the first bet in
[LLP 0004 §5](0004-holy-grails.research.md#5-recommended-bets).

| Sub-LLP | Proposed mechanism | Potential benefit | First useful experiment |
|---|---|---|---|
| [0006.020: Cross-target lockstep](0006.020-cross-target-lockstep.rfc.md) | Run each portable product test under one fake script on Pilot and on every claimed target; fail on the first portable trace mismatch, shrunk to its shortest prefix | The one-language claim is checked by the tests the products already have; target drift shows up on the edit that introduced it | M0 tests on Pilot and a second evaluator, with the divergence classes both products already hit seeded in |
| [0006.021: Effect transcripts as oracles](0006.021-effect-transcripts.rfc.md) | Freeze the portable projection of a passing run — inputs, fake script, effects, errors, resources, results — and accept a later body when it matches | The test half of the migration becomes data; the oracle survives deletion of the incumbent and of handwritten assertions | One incumbent module's tests recorded, then seeded semantic edits versus projection-preserving refactors |
| [0006.022: Disjoint-cone integration](0006.022-disjoint-cone-integration.rfc.md) | An edit's cone is the set of Sunfish artifact keys it invalidates; disjoint cones integrate by union, and an overlap reruns only the intersection, keeping a four-way result when both edits move one test | Fleet integration cost follows overlap; a quiet union reruns nothing, and a behavioral interaction is a named witness | Three edit pairs on a multi-module fixture: disjoint bodies, a shared interface, and a seeded interaction |
| [0006.023: Derived cost shapes](0006.023-derived-cost-shapes.rfc.md) | Classify each public function as independent of an input, proportional to a named bound, data-dependent, or unknown, and diff that class across an edit | Unbounded scans and per-element effects become a review line while fixtures are still small | A dozen hot-path shapes, with seeded worsenings and edits that should stay quiet |

[inferred] Suggested order: 0006.021 and 0006.023 can be probed against one
interpreter and a recorded trace or a hand-written IR walk. 0006.020 needs a
second evaluator and should wait until that lowering exists, otherwise the
comparator is only tested against itself. 0006.022 needs complete artifact
keys; if ordinary body edits already cone to the whole graph, the savings
are gone and the work belongs with 0006.004. The same working-set choice as
above applies: these four are indexed here and are not linked into
`llp/current/`.

## What this adds to the existing design

[observed] [LLP 0004](0004-holy-grails.research.md) surveys broad opportunities
such as useful purity, parallelism, resource bounds, and verified optimization.
[LLP 0001](0001-fire-language-design.rfc.md) already proposes effects,
determinism, compiler queries, explicit interfaces, and caching. This document
indexes the seven specific extensions requested in the conversation; it does
not replace those broader documents.

[inferred] State-dependent facts extend value refinements to assumptions about
particular mutable state. Incremental computation concerns running programs,
beyond incremental compilation. Typed tasks give the query service an explicit
implementation boundary. Behavioral contracts describe a relation between
revisions, beyond tests of either revision alone. Edit-aware optimization uses
cache dependencies to choose transformations, beyond explaining misses.
Representation search extends function variants across an abstract data type.
Planned effects add operation-specific laws beyond the coarse `io` effect.

[inferred] These extensions require explicit decisions where they meet the
current draft. Holes need an incomplete editor state separate from executable
checked IR. Representation search needs private layout abstraction; observable
layout remains fixed. Planned reads need a new opt-in semantic boundary because
the current portable contract observes effect and task ordering. Each child
records those changes rather than assuming the existing spec already permits
them. Core specs are not silently amended by this collection.

## Suggested order of investigation

[inferred] Begin with **typed implementation tasks** and **behavioral change
contracts**, once the relevant checker and Pilot interfaces exist. They expose
information the planned tools already need and directly test the agent-native
goal. Their first versions can use explicit function holes and existing test
executions; neither needs general synthesis or whole-program equivalence.

[inferred] Probe **state-dependent facts** on one collection API, keeping
static invalidation separate from runtime version checking. Treat **automatic
incremental computation** as the larger research bet: it could remove entire
classes of repeated work, but must earn its dependency-tracking and retention
cost. Neither requires the other to begin.

[inferred] **Edit-aware optimization** requires measured compilation and edit
history. **Representation search** requires a measured private-data bottleneck
and a trusted reference model. **Planned remote effects** requires an adapter
that can actually batch or overlap reads under a suitable consistency contract.
Investigate those when the corresponding workload exists. This order is a
recommendation, not a delivery schedule or an expansion of M0's requirements.

## Common evaluation approach

[inferred] Use the product workloads and independent oracles described in
[LLP 0005](0005-two-product-inventory-and-plan-assessment.research.md). Compare
against both an ordinary implementation and an inexpensive improvement to that
implementation, such as manual caching, a better prompt, or explicit batching.
Agree on the workload and acceptable tradeoffs before evaluating candidates.

[inferred] Count the whole cost: correctness and escaped defects, authoring
and repair work, context tokens, CPU and wall time, retained memory, compilation,
code size, and maintenance. Include cold starts, invalidation, cancellation,
failure paths, adversarial changes, and the cost of producing evidence where
they apply. A feature is worth retaining only if its supported scope and costs
are understandable and the improvement survives that comparison.

[inferred] Keep the evidence vocabulary from
[LLP 0001#32-graded-verification-assert--property-test--model-check--proof](0001-fire-language-design.rfc.md#32-graded-verification-assert--property-test--model-check--proof).
An execution witness demonstrates one difference. Differential tests cover
their executions. A bounded result names its domain. A proof names its model,
assumptions, and relation to the emitted artifact. Timeout or an unsupported
feature remains unknown. Existing product protocols and untrusted boundaries
remain subject to their original validation obligations.

## Document organization and scope

[observed] The original seven-proposal collection displaced six supporting
links from `llp/current/`. Subsequent triage and workload additions have changed
the working set; its links are the current selection. The supporting documents
keep their paths and remain reachable here and in the language design:

- [Types as schemas](0001.000-types-as-schemas.rfc.md).
- [Hand-tuned variants](0001.001-hand-tuned-variants.rfc.md).
- [Lean verification](0002-lean-verification.rfc.md).
- [Prior-art synthesis](0003-prior-art-lessons.research.md).
- [Holy grails](0004-holy-grails.research.md).
- [Two-product inventory](0005-two-product-inventory-and-plan-assessment.research.md).

[inferred] This is documentation work only. It creates no implementation
assignment, gate, registry, metrics service, solver integration, remote cache,
or consumer-repository change. First experiments are proposals for future
work, not commands that can run against Laser today. If a child is selected,
extend its covering language or toolchain section with the experimentally
supported contract; keep the original proposal path as rationale.

## Confidence and open questions

[observed] The sources support individual mechanisms, not Laser's proposed
combination or a predicted speedup. Laser has no runnable implementation to
measure. The later independent triage and experiment records are linked above;
their individual scopes and limitations matter more than a blanket endorsement
of the collection.

[inferred] Confidence is strongest that typed context and concrete behavioral
witnesses are useful interfaces to test. Confidence in automatic speedups is
lower: maintenance graphs, extra indexes, and optimization search can consume
more work than they save. The main open questions are which product slice has
enough repeated cost, how much additional semantic machinery it needs, and
whether the same outcome is cheaper as an ordinary library or tool feature.

## Triage — 2026-10-20

[confirmed] ccheever, 2026-10-20: asked Claude and Astra (max) to review this
collection independently and decide, between them, which proposals to
incorporate now, test with an experiment, set aside, or discard, and whether
the language's spec or design should change to enable anything special.

[observed] The decision is [LLP 0006.024](0006.024-novel-ideas-triage.decision.md),
with the blind GPT review preserved in
[its review artifact](reviews/0006-novel-ideas-triage.gpt.md). It is Draft.
[confirmed] ccheever, 2026-10-20: accepted its five incorporate-now rows,
which were written into the Draft specs, and asked for its twelve
experiments, which were dispatched to the fleet; it changes no child's status.
[observed] All twelve experiments ran on 2026-10-21; each child carries an
"Experiment result" section, the decision carries the tally, and the
unabridged reports are under `llp/reviews/`.
[observed] A third round on 2026-10-21 generated 310 further ideas on four axes
(build, browser, agent, perf) against an exclusion index of everything above,
tagged them, and screened the 290 survivors blind in two families; the
decision is [LLP 0006.041](0006.041-idea-round-three-screen.decision.md), with
GPT's screens in [its review artifact](reviews/0006.041-idea-round-three-screen.gpt.md).
[confirmed] ccheever, 2026-10-21: the five killed proposals are Withdrawn and
the five set-aside proposals are Shelved; see the decision's tally. Its link replaces the link to
[0006.004](0006.004-edit-aware-optimization.rfc.md) in `llp/current/`, which
both reviewers set aside.

## 250 further candidates — 2026-10-20

[confirmed] ccheever requested 250 new ideas, an evaluation of every idea, and
a ranked top ten worth considering or keeping. During this task ccheever added
Exposé to Laser's target products and clarified that high implementation costs
are acceptable for interesting properties or large benefits.

[inferred] This is a broad design search, not 250 recommendations. The unit is
a concrete additional mechanism or guarantee, including library and toolchain
ideas. Related candidates are separated only where they can be adopted or
rejected independently. “New” means a proposed delta not found in the inspected
Laser corpus, not an invention claim or a guarantee about undocumented conversations.
Some are deliberate extensions of existing mechanisms; those deltas are named.
The evaluation and ranking are one author's judgments, not independent reviews,
measured results, or accepted design.

### Context and novelty screen

[observed] Foundation is empty. The governing goals are
[LLP 0000.000](0000.000-fire-goals.principles.md), with the current candidate
language, toolchain, and target contracts in LLP 0001.002–0001.004. The screen
also used the original RFC, schema and tuned-variant proposals, prior-art
lessons, the 0006 children and their triage/experiment conclusions, and the
new game, portable-execution, TigerBeetle, and SQLite proposals
(LLP 0001.006–0001.009). The SQLite proposal was being expanded during this
survey; its scoped page access, recoverable allocation, persistence contracts,
and embedding topics were treated as already considered.

[observed] A final overlap pass also examined the newly added media, consumer
application, AOT TypeScript runtime, GPU, and version-control drafts
(LLP 0001.010–0001.014). It replaced entries overlapping their clock domains,
task combinators, generic overload policy, partial-update states, and structural
record discussion. Related entries below name a further mechanism rather than
claiming those workload requirements as new.

[inferred] Excluded as already considered: ordinary effects/capabilities,
ownership/regions, compiler queries, structured diagnostics, typed task context,
schema derivation, differential testing, mutation-based test checks, replay,
incremental computation, representation search, optimization variants, sound
caching, stored I/O leases, generic no-allocation phases, game borrowing,
CPU–GPU layout generation, and ordinary hot reload/OTA. Previously shelved or
killed ideas do not become new because the target set grew.

[observed] Exposé's local origin is `https://github.com/ccheever/expose.git`;
the inspected checkout was `354f968b0d51069be631cf817b408ee545c716a0`. Its
[architecture][expose-architecture], [capability-broker proposal][expose-broker],
and [memory-pressure proposal][expose-memory] supply OS workload context.
These are documentation observations, not a complete port inventory or evidence
that the proposed OS mechanisms all run. Exposé uses a Linux substrate; Laser
need not replace Linux to be useful for OS development.

[inferred] Active constraints remain [RULES](../rules/RULES.md) and
[NOT-DOING](../rules/NOT-DOING.md): keep research Draft, assign no implementation
by implication, and preserve existing product boundaries. This section extends
the covering research document; it adds no gate, tracker, or working-set link.
The potential hand-off is a focused RFC or experiment for selected candidates,
after a human chooses them; no such selection is inferred here.

### How every candidate is evaluated

[inferred] Priority is **valuable new property, target fit, and plausible
mechanism**, in that order. Implementation cost is reported separately and is
not subtracted mechanically. A difficult feature can rank above an easy one.
An attractive guarantee with no credible enforcement boundary still loses.
Compare against a library or existing tool before buying compiler complexity.

- **Fit:** E = exact2; S = snapback4; O = Exposé. A listed fit is a prospective
  use, not proof of demand. O includes conditional driver/kernel-facing work.
- **Cost:** L = contained library/tool work; M = substantial library or compiler
  feature; H = major cross-cutting compiler/runtime work; X = research program
  with uncertain feasibility. These are relative scope estimates, not dates.
- **Keep:** retain for serious consideration. **Explore:** worthwhile if its
  named limitation or workload is resolved. **Pass:** insufficient value for
  these products in the proposed form. A Keep is not an implementation promise.
- Each row gives both the benefit and the main reason it might fail. The top
  ten below are selected from the complete pool, with more demanding tests.

### 001–010: Numbers, text, and semantic domains

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|
| 001 | Infer dimensional units through arithmetic and generic calls. | Prevents unit mistakes without hand-branding every intermediate; ordinary libraries may cover most cases. | E/O | M | Keep |
| 002 | Distinguish affine points from vectors, with checked coordinate transforms. | Prevents origin/space errors in graphics; adds an algebra beyond unit checking. | E/O | M | Explore |
| 003 | Propagate numerical error intervals through a supported arithmetic subset. | Makes approximation bounds reviewable; correlated inputs can make intervals uselessly wide. | E/S/O | H | Explore |
| 004 | Carry rounding policy in decimal arithmetic contexts. | Makes money and settings computations exact and explicit; demand may justify a library only. | E/S | M | Explore |
| 005 | Track Unicode normalization form through string operations. | Prevents comparison/key inconsistencies; normalization must remain an explicit product decision. | E/S/O | M | Explore |
| 006 | Use distinct byte, scalar, grapheme, and UTF-16 position spaces with checked conversion. | Prevents text-editor boundary defects; grapheme positions depend on text and Unicode version. | E/O | M | Keep |
| 007 | Check deadline policies for suspend: pause, expire, or bounded catch-up, propagated through nested tasks. | Prevents inconsistent resume behavior beyond distinguishing clock domains; adapters must report discontinuities honestly. | E/S/O | M | Keep |
| 008 | Attach explicit maximum-age requirements to observations at their use sites. | Rejects stale sensor/cache decisions; freshness requires trusted clocks and often runtime checks. | E/S/O | M | Explore |
| 009 | Track numeric scale separately from representation for fixed-point algorithms. | Enables predictable DSP/graphics arithmetic; inference and overflow policy can become complicated. | E/O | M | Explore |
| 010 | Offer a checked logarithmic-number representation with explicit conversion error. | Helps extreme-range probability products; little demonstrated demand in the target products. | E/S | M | Pass |

### 011–020: Protocols and service boundaries

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|
| 011 | Protocol types track legal message sequences and move-only endpoint states. | Prevents wrong-order service calls and forgotten protocol obligations; peer failure still needs explicit handling. | E/S/O | H | Keep |
| 012 | Project one multiparty conversation into checked roles for several services. | Catches inconsistent distributed workflows; projection restrictions can exclude realistic protocols. | S/O | X | Explore |
| 013 | Negotiate protocol error vocabularies while preserving unknown remote failures. | Avoids exhaustive local matches silently losing new errors; version negotiation adds state. | E/S/O | M | Explore |
| 014 | Type transports by delivery/order guarantees rather than a generic send API. | Prevents assuming reliable delivery over lossy channels; wrappers must not overstate host guarantees. | S/O | M | Explore |
| 015 | Decode wire data and transferred resource handles as one ownership transaction. | Stops descriptor leaks and payload/handle mismatches; rollback of partial receipt is intricate. | E/O | H | Keep |
| 016 | Check protocol upgrades by trace-language inclusion for a finite-state subset. | Finds sequencing incompatibilities beyond schema diffs; expressive protocols exceed the decidable subset. | S/O | H | Explore |
| 017 | Require a protocol-specific drain acknowledgment before endpoint retirement. | Makes graceful shutdown checkable; an unavailable peer requires a separate abort path. | S/O | M | Explore |
| 018 | Make stream credits affine tokens conserved across producer/consumer boundaries. | Bounds queued messages without trusting every producer; credit loss/recovery must be specified. | E/S/O | H | Keep |
| 019 | Bind each response type and handle set to its originating request token. | Prevents response misrouting and confused request state; dynamic multiplexers need existential packaging. | E/S/O | M | Explore |
| 020 | Inspect a service's protocol compatibility before activating its implementation. | Rejects unusable service combinations early; compatibility cannot promise availability or correctness. | S/O | M | Pass |

### 021–030: Async completion, cancellation, and time

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|
| 021 | Cancellation returns not-started, committed, or outcome-unknown obligations. | Prevents treating cancellation as rollback or blindly retrying a write; requires truthful adapters. | E/S/O | H | Keep |
| 022 | Bounded cancellation shields expose the work delaying scope shutdown. | Protects tiny invariant-restoration sequences; an unbounded shield would defeat structured cancellation. | E/S/O | M | Explore |
| 023 | Check rollback-safe mutation scopes across cancellation using an explicit undo discipline. | Preserves local invariants on interrupted updates; journaling costs may exceed simpler staging. | E/S/O | H | Explore |
| 024 | Watermark-typed streams distinguish complete event-time windows from provisional results. | Prevents premature finalization in event analytics; current target demand is weak and watermark assumptions are external. | S/O | H | Pass |
| 025 | Propagate one absolute deadline through nested RPC and retry operations. | Stops timeout inflation across layers; cross-machine clocks require remaining-budget translation. | E/S/O | M | Explore |
| 026 | Distinguish clean stream exhaustion from cancellation and truncated delivery. | Prevents accepting incomplete streams as complete; extra variants affect every consumer. | E/S/O | L | Explore |
| 027 | Compile opted-in isolated computations into cooperatively interruptible chunks. | Keeps long computations responsive; yielding must not silently change observable interleavings. | E/O | H | Explore |
| 028 | Check progress for a finite event-loop dependency model with stated fairness. | Finds permanently pending tasks; general liveness cannot be inferred from effect rows. | E/S/O | X | Explore |
| 029 | Async generators use one affine pull token to forbid overlapping advancement. | Makes streaming ownership and cancellation predictable; may be achievable with ordinary library types. | E/S/O | M | Pass |
| 030 | Carry urgency through awaited service dependencies, with bounded donation. | Reduces priority inversion on user-visible paths; scheduler and host cooperation are essential. | E/O | H | Keep |

### 031–040: Concurrency and synchronization

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|
| 031 | Check lock order together with interrupt/preemption/sleep context requirements. | Rules out dangerous context/locking combinations; foreign calls and dynamic lock sets complicate checking. | E/S/O | H | Keep |
| 032 | Give atomic algorithms an axiomatic weak-memory model and executable litmus tests. | Tests ordering assumptions beyond deterministic scheduling; model/architecture fidelity is difficult. | S/O | H | Keep |
| 033 | Expose epoch reclamation through checked read sections and retirement tokens. | Enables safe read-mostly concurrent structures; stalled readers can retain memory indefinitely. | E/S/O | H | Explore |
| 034 | Speculate parallel isolated mutations and commit only nonconflicting changes. | Finds parallelism beyond disjoint slices; retries and conflict tracking can erase the gain. | E/S/O | X | Explore |
| 035 | Validate concurrent operation histories against declared linearization models. | Finds bugs sequential oracles miss; history search and abstraction quality bound the evidence. | S/O | H | Explore |
| 036 | Make work-stealing deques transfer task and cancellation ownership atomically. | Prevents lost/doubly-owned tasks; probably belongs in one verified runtime implementation. | E/O | H | Pass |
| 037 | Use dependency levels for blocking waits on channels/futures, beyond mutex ordering. | Rejects some communication deadlocks; dynamic service topologies may require runtime checking. | S/O | H | Explore |
| 038 | Diagnose shared writable cache lines from ownership and sampled access profiles. | Finds false sharing without guessing from layout; target-specific measurements remain necessary. | E/S/O | M | Explore |
| 039 | Define an opt-in concurrency contract by partial-order observations. | Permits independent work without forcing total trace order; weakens the current determinism model substantially. | E/S/O | X | Explore |
| 040 | Transfer an entire mutable object island after checking that no outside aliases remain. | Enables actor-style graph migration without deep copies; dynamic alias accounting is expensive. | E/O | H | Explore |

### 041–050: Data security and integrity

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|
| 041 | Track confidentiality flows, including control dependence, with explicit declassification. | Restricts where private data can go despite broad I/O grants; annotation and trusted-boundary costs are large. | E/S/O | X | Keep |
| 042 | Check a constant-time subset for secret-dependent branches and memory addresses. | Gives cryptographic code a stronger property than memory safety; hardware timing remains a separate obligation. | S/O | H | Keep |
| 043 | Compose quantitative privacy budgets through approved statistical releases. | Bounds aggregate disclosure under a named privacy model; wrong data assumptions invalidate the guarantee. | S/O | X | Explore |
| 044 | Track input integrity and require explicit endorsement before authority-bearing decisions. | Prevents untrusted configuration from directing privileged actions; overlaps confidentiality infrastructure but proves a different property. | E/S/O | H | Keep |
| 045 | Make secret-buffer erasure a verified lowering obligation, including generated copies. | Reduces accidental secret persistence; registers, foreign copies, and storage need separate limits. | S/O | H | Explore |
| 046 | Give sanitizers destination-specific certificates, rather than a universal safe-string type. | Prevents SQL/HTML/shell sanitizer confusion; certificates must be issued only by correct libraries. | E/S/O | M | Explore |
| 047 | Declare enclave entry/exit policies and check which data crosses each direction. | Supports protected computations; device availability and the enclave trust model constrain use. | S/O | X | Pass |
| 048 | Track erasable derivations so deletion invalidates declared caches and indexes. | Makes forgetting data less error-prone; cannot revoke disclosures or undeclared foreign copies. | E/S/O | X | Explore |
| 049 | Version encryption-key epochs in stored values and require explicit rekey transitions. | Makes mixed-key migration failures visible; cryptographic policy should remain library-owned. | S/O | M | Pass |
| 050 | Type cryptographic hashes/signatures by protocol domain and encoding identity. | Prevents cross-protocol signature and digest reuse; disciplined wrappers may provide the whole benefit. | E/S/O | M | Explore |

### 051–060: Authority and isolation

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|
| 051 | Scope revocable authority borrows and require revalidation after suspension. | Prevents stale permissions across awaits; the broker must define the operation's revocation/commit race. | E/S/O | H | Keep |
| 052 | Restrict delegated capabilities by recipient identity as well as resource scope. | Prevents authority laundering through another principal; OS identity must be trustworthy. | S/O | H | Explore |
| 053 | Generate and test OS sandbox restrictions for a component's foreign-code boundary. | Constrains native dependencies beyond trusted declarations; compiler summaries cannot contain arbitrary native code alone. | E/S/O | H | Keep |
| 054 | Make cross-app resource handoff require a broker-issued, recipient-bound receipt. | Preserves user-mediated transfer semantics; most enforcement belongs in Exposé's broker. | O | M | Pass |
| 055 | Consume one-use interaction tokens for gesture-authorized operations. | Prevents delayed or duplicated privileged UI actions; authentic event provenance is a host obligation. | E/O | M | Explore |
| 056 | Require threshold authority assembled from independent approving principals. | Supports sensitive recovery/admin operations; too specialized for a language primitive. | S/O | H | Pass |
| 057 | Bind consent to a typed operation description and reject changed parameters at execution. | Prevents approving one action and executing another; mutable external state still needs validation. | E/O | M | Pass |
| 058 | Resolve filesystem paths under directory capabilities with race-safe containment. | Prevents traversal/symlink escape; portable implementations need explicit host-specific guarantees. | E/S/O | M | Explore |
| 059 | Make incompatible trust domains a checked prohibition on co-location. | Preserves intended fault/security separation during packaging; policy can become inflexible. | E/S/O | H | Explore |
| 060 | Generate finite-state monitors around trusted foreign APIs. | Detects boundary contract violations at runtime; cannot repair arbitrary corruption inside native code. | E/S/O | H | Explore |

### 061–070: Resource admission and overload

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|
| 061 | Reserve composable memory/work/handle capacity before starting a task; transfer permits with ownership. | Bounds admitted work across components; complete accounting and deadlock-free reservation need careful design. | E/S/O | H | Keep |
| 062 | Assign shared retained memory to explicit accounting owners with transferable charges. | Makes app/service quotas meaningful; sharing and cycles make fair attribution contentious. | E/S/O | H | Explore |
| 063 | Derive peak-live-memory bounds using lifetime overlap, rather than total allocation counts. | Helps size pools and admit work; recursion and opaque callees can leave bounds unknown. | E/S/O | H | Keep |
| 064 | Reserve emergency capacity that only cleanup/recovery operations can consume. | Keeps failure handling possible under exhaustion; unused headroom has real opportunity cost. | S/O | M | Explore |
| 065 | Propagate loss/coalescing semantics through stream types and reject exact aggregates over lossy input. | Prevents downstream code silently treating samples as complete history; deliberate approximations need explicit types. | E/S/O | M | Keep |
| 066 | Mark recomputable caches with typed eviction/reconstruction contracts. | Lets memory-pressure handling reclaim useful categories safely; reconstruction may miss latency budgets. | E/S/O | M | Explore |
| 067 | Transfer quota ownership across service boundaries without minting new capacity. | Prevents chains of services amplifying one admission; cross-process accounting needs trusted runtime support. | S/O | H | Explore |
| 068 | Expose fair-share scheduler contracts with explicit starvation assumptions. | Makes background progress testable; host scheduling can invalidate stronger promises. | S/O | H | Explore |
| 069 | Charge downstream service CPU to the requesting principal through donated budgets. | Limits service abuse and hidden work; host support and nested donation are difficult. | S/O | H | Explore |
| 070 | Select approximate implementations under explicit quality envelopes and resource pressure. | Preserves responsiveness by trading quality deliberately; equivalence-based tuned variants cannot justify it. | E/O | H | Keep |

### 071–080: Mobile lifecycle and power

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|
| 071 | Serialize eligible async continuations at declared checkpoints and rebind authority on resume. | Lets useful work hibernate without a resident process; schema, effects, and code-version compatibility are hard. | E/S/O | X | Keep |
| 072 | Require bounded wake leases for operations that keep a device awake. | Makes power leaks an ownership violation; physical power behavior still depends on the OS/device. | O | M | Explore |
| 073 | Pin calendar-rule versions and distinguish civil recurrences from elapsed-time timers. | Makes scheduled behavior reproducible across rule updates; timezone changes still require explicit product migration. | E/S/O | M | Explore |
| 074 | Constrain foreground-only callbacks so they cannot escape the active lifecycle scope. | Stops background use of foreground authority; lifecycle transitions and in-flight calls need arbitration. | E/O | M | Explore |
| 075 | Compute a trace's dependency path to first visible response and attribute delay. | Focuses optimization on perceived latency; requires correlated host/compositor events. | E/O | H | Explore |
| 076 | Coalesce timers only within caller-declared slack intervals. | Reduces wakeups while preserving stated timing needs; actual energy gains require device measurements. | E/O | M | Explore |
| 077 | Lower restricted event predicates into host-side wake filters. | Avoids waking processes for irrelevant events; filter semantics and host support vary. | S/O | H | Explore |
| 078 | Type readiness milestones by the observable UI/service capability they establish. | Prevents announcing ready before usable behavior; may be better expressed as product tests. | E/O | M | Pass |
| 079 | Attribute measured energy to effect/task scopes with explicit uncertainty. | Reveals battery costs beyond CPU time; sensors are noisy and attribution is not additive. | E/O | H | Pass |
| 080 | Audit whether a process is freeze-safe by checking live external loans and synchronization. | Avoids freezing a service while it blocks others; opaque host dependencies limit completeness. | O | H | Explore |

### 081–090: Devices and physical memory

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|
| 081 | Check CPU/device ownership transitions together with DMA mapping and cache synchronization. | Prevents incoherent access despite stable buffer lifetime; device/driver contracts remain trusted. | E/S/O | H | Keep |
| 082 | Describe MMIO registers by read/write side effects and generate legal operations. | Prevents accidental read-modify-write and destructive reads; hardware descriptions can be wrong. | O | M | Explore |
| 083 | Separate CPU virtual, physical, bus, and IOMMU address spaces in pointer types. | Prevents passing an address meaningful in the wrong domain; unsafe conversions need a precise boundary. | O | H | Explore |
| 084 | Require hot-unplug quiescence before driver-owned mappings can be reused. | Contains device-removal races; malicious/broken DMA hardware requires hardware isolation too. | O | H | Explore |
| 085 | Rematerialize selected pure intermediates under a peak-memory budget with explicit recomputation costs. | Fits larger pipelines into limited memory; repeated work can violate latency or energy budgets. | E/S/O | H | Keep |
| 086 | Tie IOMMU mapping authority to bounded apertures and mapping lifetimes. | Limits what a device can address; only a trusted driver/IOMMU implementation enforces it. | O | H | Explore |
| 087 | Validate scatter/gather descriptors against their owning buffer fragments. | Prevents out-of-range or prematurely released fragments; descriptor checking costs must be amortized. | S/O | M | Explore |
| 088 | Check cache-line separation required by noncoherent memory synchronization. | Prevents invalidating another object's dirty data; hardware-specific granularity reduces portability. | O | H | Explore |
| 089 | Give device accesses exact bus-width and indivisibility requirements. | Stops a lowering from splitting a required single register transaction; backend/device coverage is costly. | O | H | Explore |
| 090 | Represent recoverable hardware faults as quarantined resource states. | Allows controlled device degradation instead of global failure; some faults cannot be contained. | O | H | Pass |

### 091–100: Kernel-facing and freestanding execution

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|
| 091 | Audit final linked binaries for forbidden runtime helpers, TLS, allocation, and unwind dependencies. | Checks freestanding claims after lowering/linking; symbol scans alone miss indirect behavior. | E/S/O | M | Explore |
| 092 | Check interrupt-handler calling conventions, saved registers, and return paths. | Reduces handwritten entry/exit mistakes; architecture-specific assembly remains necessary. | O | H | Pass |
| 093 | Type boot stages by available mappings, allocators, and privilege facilities. | Prevents using facilities before initialization; a closed bootstrap library may be enough. | O | M | Pass |
| 094 | Couple page-table changes to required TLB shootdown completion tokens. | Prevents reuse while other cores retain mappings; architecture and kernel integration are substantial. | O | H | Explore |
| 095 | Bound stack use across calls and declared interrupt nesting. | Detects kernel stack exhaustion before deployment; recursion and unknown assembly break exact bounds. | O | H | Explore |
| 096 | Require stable snapshots or checked access for attacker-mutable shared/user memory. | Prevents validation/use races at trust boundaries; copying may beat sophisticated access protocols. | E/O | H | Keep |
| 097 | Track potential page faults as an execution-context requirement. | Rejects faulting operations in fault-sensitive paths; allocation-free alone cannot establish this property. | O | H | Explore |
| 098 | Make CPU-local access require a guard that forbids migration until release. | Prevents per-CPU pointer misuse; interrupts and preemption need host-specific semantics. | O | M | Explore |
| 099 | Bind CPU-feature-dependent code to migration-safe feature/affinity guarantees. | Supports heterogeneous cores safely; scheduling constraints may cost more than conservative codegen. | E/O | H | Explore |
| 100 | Compile emergency diagnostic paths into bounded, allocation-free records. | Preserves useful fault information under failure; a small purpose-built logging library may suffice. | O | M | Pass |

### 101–110: Persistence and recovery

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|---|
| 101 | Check invariants relating volatile state, durable state, and every allowed recovery entry. | Makes crash safety a compositional program property beyond fault tests; storage assumptions and proof burden are substantial. | S/O | X | Keep |
| 102 | Persist typed recovery obligations for interrupted multi-step operations. | Prevents forgetting unfinished work after restart; obligation execution must itself tolerate interruption. | E/S/O | H | Explore |
| 103 | Require data-loss accounting for durable schema migrations. | Exposes dropped information even when a new schema accepts the output; deciding acceptable loss stays human-owned. | E/S/O | H | Keep |
| 104 | Prove an encoder preserves a declared logical order for a restricted codec language. | Protects database index correctness beyond sample fixtures; arbitrary encoders remain outside the proof subset. | S | H | Explore |
| 105 | Make durable reclamation consume a witness that all relevant readers/replicas advanced. | Prevents premature log/tombstone deletion; membership changes complicate the witness protocol. | S/O | H | Explore |
| 106 | Check that recovery-critical correctness does not depend on destructors running. | Finds crash-unsafe cleanup assumptions; control-flow analysis alone cannot prove arbitrary recovery invariants. | S/O | H | Explore |
| 107 | Track dirty, flushed, and fenced states for explicitly persistent memory mappings. | Prevents confusing CPU visibility with persistence; only worthwhile on an applicable storage substrate. | S/O | H | Pass |
| 108 | Preserve unknown wire fields through read-modify-write migrations. | Prevents old software destroying newer data; opaque data retention adds space and validation questions. | E/S/O | M | Explore |
| 109 | Derive authenticated projections that verify selected record fields without decoding all fields. | Enables efficient selective trust; requires a new authenticated format, not existing-wire magic. | S/O | H | Explore |
| 110 | Specify compaction as a refinement relation between histories and check implementations against it. | Protects log semantics during deletion/reordering; a good abstract model is expensive to author. | S/O | H | Pass |

### 111–120: Distributed state and transport laws

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|---|
| 111 | Bind retryable writes to typed idempotency keys and a stated deduplication lifetime. | Prevents unsafe retry assumptions; servers must actually persist/enforce the promised deduplication. | E/S/O | H | Keep |
| 112 | Index read results by consistency guarantees and require explicit weakening. | Prevents using eventual results where snapshot/linearizable reads are required; distributed guarantees cannot come from types alone. | S/O | H | Explore |
| 113 | Use verified conditional commutativity laws to reorder writes inside an opt-in boundary. | Unlocks concurrency beyond batching reads; observations, failures, and side effects limit valid laws. | S/O | X | Explore |
| 114 | Type compensation obligations for distributed sagas separately from atomic rollback. | Makes partial completion explicit; compensation can fail and cannot undo arbitrary external events. | E/S/O | H | Explore |
| 115 | Derive mergeable replicated data types from a checked algebra of operations. | Reduces convergence mistakes; algebraic convergence does not establish product-level correctness. | E/S | X | Explore |
| 116 | Classify offline mutations by the invariants they can preserve without coordination. | Prevents optimistic acceptance of impossible offline actions; requires explicit application invariants. | E/S/O | X | Keep |
| 117 | Carry tenant identity through cache keys and storage interfaces as a checked parameter. | Prevents accidental cross-tenant cache reuse; escape hatches and shared resources need deliberate policy. | E/S/O | M | Keep |
| 118 | Represent distributed time as uncertainty intervals when ordering needs real-time evidence. | Stops false total-order assumptions; stronger clocks do not remove network uncertainty. | S/O | H | Pass |
| 119 | Propagate causal context through asynchronous service calls and trace collection. | Reconstructs cross-process causality without trusting wall-clock order; metadata and privacy cost can grow. | E/S/O | M | Explore |
| 120 | Derive bounded anti-entropy reconciliation from type-aware Merkle structures. | Avoids shipping whole datasets to compare them; canonicalization, authorization, and skewed data complicate it. | S | H | Pass |

### 121–130: Parsing and data ingress

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|---|
| 121 | Model incremental parser state and consumed buffer ownership together. | Enables safe streaming without retaining every input chunk; cross-chunk values complicate borrowing. | E/S/O | M | Explore |
| 122 | Offer a pattern language with statically bounded matching complexity. | Prevents accidental catastrophic backtracking; rejects useful patterns outside the chosen class. | E/S/O | M | Explore |
| 123 | Define bidirectional grammars with checked parse/print laws. | Reuses one format description for parsers and printers beyond schemas; ambiguity and whitespace policies need explicit treatment. | E/S/O | H | Explore |
| 124 | Preserve foreign syntax trivia and unknown constructs in typed translation trees. | Enables incremental source migration with less information loss; Laser's canonical source itself does not need this. | E/O | H | Pass |
| 125 | Validate immutable serialized fields on demand while distinguishing partially and fully validated values. | Avoids decoding unused data; deferred failures must never masquerade as complete validation. | E/S/O | H | Keep |
| 126 | Expose compressed-column operations that can filter/project without full materialization. | Reduces memory and bandwidth; specialized formats and kernels may outweigh generality. | S/O | H | Explore |
| 127 | Check dependent shape relations across decoded arrays and dimensions. | Prevents inconsistent tensor/image/message shapes; unrestricted dependent types would exceed the intended scope. | E/S/O | H | Keep |
| 128 | Accumulate independent decoding errors within explicit work and diagnostic budgets. | Improves agent repair from one ingress attempt; continuing after structural corruption needs care. | E/S/O | M | Explore |
| 129 | Certify bounded lookbehind and retained-buffer size for streaming grammars. | Gives real parser memory bounds; excludes grammars needing arbitrary history. | E/S/O | H | Pass |
| 130 | Search for canonicalization collisions relevant to signatures, keys, and equality. | Finds distinct inputs that collapse unexpectedly; bounded search is evidence, not a universal injectivity proof. | E/S/O | M | Explore |

### 131–140: Collections and data transformations

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|---|
| 131 | Fuse iterator pipelines only under an explicit effect/failure-order contract. | Avoids intermediate collections while preserving observable behavior; ordinary optimizers may cover the useful subset. | E/S/O | H | Pass |
| 132 | Offer persistent collections with value semantics and visible sharing/retention costs. | Makes undo and snapshots cheap to express; pointer chasing and retained history can dominate. | E/S/O | M | Keep |
| 133 | Preserve deterministic iteration while randomizing collision defenses internally. | Resists hash flooding without changing program results; seed secrecy and worst-case fallback still matter. | E/S/O | M | Pass |
| 134 | Carry statistical error/confidence contracts in probabilistic sketch results and their composition. | Prevents approximate counts being consumed as exact values; correlation and adversarial inputs can invalidate bounds. | E/S/O | H | Explore |
| 135 | Require checked comparator-law evidence for optimized ordered-collection implementations. | Prevents invalid custom ordering from corrupting invariants; proving useful comparators may be burdensome. | E/S/O | H | Pass |
| 136 | Bind resumable traversal cursors to stable snapshot ownership and explicit expiration. | Makes paginated async iteration honest; retaining snapshots can block reclamation. | E/S/O | M | Explore |
| 137 | Optimize streaming chunk size under explicit memory and latency envelopes. | Avoids hand-tuned batching across pipelines; feedback instability and workload changes can defeat tuning. | E/S/O | H | Explore |
| 138 | Check cross-record relational invariants at a declared transaction boundary. | Moves some database errors before publication; Laser should expose a library protocol, not absorb SQL semantics. | S/O | H | Explore |
| 139 | Derive hashing from a declared canonical equality representation. | Keeps custom equality and hashing consistent; computing canonical forms may be expensive. | E/S/O | M | Pass |
| 140 | Provide rank-polymorphic array operations with checked shape equations. | Simplifies image/scientific transforms; insufficient present demand for a core array language. | E/O | H | Pass |

### 141–150: Performance properties beyond equivalent function variants

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|---|
| 141 | Accept checked algebraic laws as vectorization/reduction permissions. | Enables safe transformations the optimizer cannot infer; false laws must not be trusted silently. | E/S/O | H | Explore |
| 142 | Represent long transform chains by invertible deltas instead of full copies. | Saves undo/history memory; not every transformation has a compact inverse. | E/S/O | M | Pass |
| 143 | Search numeric precision under explicit end-to-end error bounds. | Can reduce bandwidth and arithmetic cost; error analysis and adversarial inputs make certification difficult. | E/O | X | Explore |
| 144 | Change private data representation between declared workload phases using checked conversion. | Allows write-optimized construction and read-optimized execution; transition costs can dominate. | E/S/O | H | Explore |
| 145 | Require speculative execution transformations to respect declared side-channel boundaries. | Protects sensitive code beyond functional equivalence; microarchitectural models are incomplete. | S/O | X | Pass |
| 146 | Optimize linked code placement against measured instruction-cache working sets. | Targets cold-start and tail latency; profile drift and platform linker behavior limit benefit. | E/O | H | Pass |
| 147 | Express vector-length-agnostic algorithms with checked predication obligations. | Makes scalable SIMD usable without fixed-width assumptions; requires backend-specific validation. | E/S/O | H | Explore |
| 148 | Check software-prefetch addresses and permission before issuing target hints. | Avoids unsafe address speculation in tuned code; modern hardware may gain little. | S/O | M | Pass |
| 149 | Represent streaming-store intent with explicit visibility/fence obligations. | Reduces cache pollution for large writes; incorrect reuse assumptions can hurt performance or correctness. | E/S/O | M | Pass |
| 150 | Choose static-table compression using a declared decoding-time/space envelope. | Reduces binary/download size predictably; often better as an offline data tool. | E/O | M | Pass |

### 151–160: Checking and build architecture

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|---|
| 151 | Emit independently checkable interface certificates for separately compiled packages. | Reduces repeated trust/checking work; certificate design and versioning may cost more than rechecking. | E/S/O | H | Explore |
| 152 | Persist solver derivations so small type/constraint edits retract individual reasons. | Reduces rechecking beyond artifact caching; complicated truth maintenance can slow ordinary cases. | E/S/O | H | Explore |
| 153 | Detect generic-instantiation growth cycles before materializing the expansion. | Turns compiler explosions into useful diagnostics; conservative detection may reject finite useful programs. | E/S/O | M | Keep |
| 154 | Compile independent item closures on demand without first lowering unrelated package bodies. | Shortens first useful execution; generated interfaces and initialization can couple apparently independent items. | E/S/O | H | Explore |
| 155 | Treat dependency feature combinations as a factored constraint problem, with counterexample configurations. | Finds feature-interaction failures without blind full matrices; valid models are hard to maintain. | E/S/O | H | Pass |
| 156 | Preserve checking proofs through verified IR rewrites instead of proving each result from scratch. | Could make aggressive transforms cheaper to validate; proof transport is a substantial research effort. | E/S/O | X | Pass |
| 157 | Report the minimal contradictory constraint set for a type/effect failure. | Helps agents fix causes instead of symptoms; computing small explanations has its own latency cost. | E/S/O | M | Keep |
| 158 | Budget monomorphization per dependency boundary and insert measured erasure adapters when legal. | Prevents one generic library from exploding downstream builds; erasure may violate runtime budgets. | E/S/O | H | Pass |
| 159 | Run one dependency graph through competing build schedulers in a reproducible simulator. | Optimizes build latency without hardware folklore; inaccurate task-cost models can mislead. | E/S/O | M | Pass |
| 160 | Reproduce compiler crashes from automatically minimized self-contained IR capsules. | Makes toolchain failures cheap to report and debug; confidential source requires local-only reduction by default. | E/S/O | M | Explore |

### 161–170: Agent construction and repair

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|---|
| 161 | Let agents construct bodies through compiler-checked actions exposing the current legal type/effect/ownership frontier. | Prevents many invalid candidates before generation finishes; action traffic and reduced search freedom may cost more. | E/S/O | H | Keep |
| 162 | Export token-level semantic masks for the supported generation grammar. | Reduces syntax/type repair directly at decoding; coupling to model inference APIs is substantial. | E/S/O | H | Explore |
| 163 | Accept patches with explicit preserved and intentionally changed semantic obligations. | Makes edit scope machine-checkable before broad tests; differs from behavior contracts by constraining construction, not only outcomes. | E/S/O | H | Explore |
| 164 | Repair several related compiler constraints as one minimum-cost edit problem. | Avoids cascades of individually reasonable fixes; the cost function may prefer semantically wrong repairs. | E/S/O | X | Explore |
| 165 | Query counterexamples to a proposed type/API generalization before committing it. | Stops agents widening interfaces from a few examples; counterexample search is bounded. | E/S/O | H | Explore |
| 166 | Learn per-project repair preferences from accepted edits while keeping checker authority separate. | Reduces repeated mechanical mistakes; local preference learning can overfit bad history. | E/S/O | H | Pass |
| 167 | Let agents submit several alternative bodies for one batched check with shared analysis. | Reduces repeated compiler/context work; encourages wasteful candidate generation without strict budgets. | E/S/O | M | Pass |
| 168 | Produce a minimum sufficient semantic explanation for one rejected construction action. | Reduces context beyond whole-item task packets; minimality and explanation quality are separate problems. | E/S/O | M | Explore |
| 169 | Discover reusable transformation rules from verified edit pairs, then recheck every application. | Automates recurring migration repairs; mined rules can have narrow or misleading applicability. | E/S/O | H | Pass |
| 170 | Synthesize intent questions from multiple behaviorally distinct implementations satisfying the current spec. | Exposes ambiguity before the human accepts an outcome; finding representative alternatives is difficult. | E/S/O | X | Keep |

### 171–180: Specifications and test generation

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|---|
| 171 | Check whether bounded combinations of contracts have any satisfying implementation/input. | Finds contradictions and vacuous acceptance; unrestricted satisfiability is undecidable. | E/S/O | H | Explore |
| 172 | Use size-change termination checks for selected recursive functions. | Admits useful terminating recursion beyond fixed loop bounds; annotations and conservative rejection remain. | E/S/O | H | Explore |
| 173 | Infer candidate inductive invariants, then require a separate checker to validate them. | Reduces proof-authoring work; inference may produce only weak or unreadable invariants. | E/S/O | X | Explore |
| 174 | Generate paired tests from declared metamorphic transformations, preserving their relation while shrinking. | Tests behavior without a complete oracle; false metamorphic laws can reject correct programs. | E/S/O | M | Explore |
| 175 | Test real host adapters against their fake/environment contracts using boundary probes. | Detects invalid modeling assumptions before trusting simulation; rare host behavior is hard to cover. | E/S/O | H | Keep |
| 176 | Generate negative authority tests that attempt denied runtime operations through real adapters. | Checks enforcement beyond static grant analysis; coverage cannot establish complete sandbox security. | E/S/O | M | Explore |
| 177 | Generate random well-typed Laser programs and compare independent semantic implementations. | Finds compiler bugs outside hand-written conformance cases; shared frontend assumptions remain a risk. | E/S/O | H | Explore |
| 178 | Shrink failing graph-shaped inputs while preserving identity and cross-object constraints. | Produces usable witnesses for complex state; constraint solving can dominate reduction time. | E/S/O | H | Explore |
| 179 | Give statistical properties explicit confidence, sample-size, and multiple-testing rules. | Makes randomized algorithm tests meaningful; users can still choose irrelevant statistical claims. | E/S/O | M | Explore |
| 180 | Schedule proof attempts by expected reusable benefit under a fixed compute budget. | Spends verification work where it can eliminate repeated obligations; predicting payoff may be unreliable. | E/S/O | H | Pass |

### 181–190: Diagnosis and measurement

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|---|
| 181 | Negate contract clauses to generate targeted examples of what each clause forbids. | Makes intent review concrete without reading code; solver limits and misleading examples need labeling. | E/S/O | H | Explore |
| 182 | Use concolic execution to reach branches ordinary seeded fuzzing misses. | Improves deep-path coverage; solver/model costs can exceed the edit-loop budget. | E/S/O | H | Explore |
| 183 | Generate heap mutations that preserve declared graph invariants while stressing aliasing. | Exercises valid complex shapes beyond byte fuzzing; maintaining generator constraints is expensive. | E/S/O | H | Explore |
| 184 | Minimize the assumptions actually needed by a proof and report removable trust. | Helps shrink trusted boundaries; minimality search may cost more than the original proof. | E/S/O | X | Pass |
| 185 | Add causal profiling that experimentally estimates the payoff of speeding up a source operation. | Finds bottlenecks ordinary sampling misranks; controlled delays can distort mobile scheduling. | E/S/O | H | Explore |
| 186 | Cluster latency modes by recorded workload and host conditions. | Separates different causes hidden by one percentile; correlations can be mistaken for causes. | E/S/O | M | Pass |
| 187 | Explain live queue stalls through a graph of withheld capacity and pending demand. | Diagnoses backpressure deadlocks rather than only slow functions; foreign queues may be invisible. | E/S/O | H | Explore |
| 188 | Evaluate debugger experiments in a rollback-only state fork with real effects forbidden. | Lets agents inspect mutations safely; large state forks need efficient copying and clear identity rules. | E/S/O | M | Explore |
| 189 | Validate that debug instrumentation preserves declared non-timing observations. | Makes instrumented evidence more trustworthy; timing-sensitive bugs can still disappear. | E/S/O | H | Pass |
| 190 | Produce typed native minidumps containing outstanding obligations and selected state, without requiring replay. | Improves low-overhead postmortems; privacy, completeness, and unwind reliability limit diagnosis. | E/S/O | H | Explore |

### 191–200: Optimization and native-boundary assurance

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|---|
| 191 | Use equality saturation within explicitly bounded optimization regions. | Explores interacting rewrite sequences; compile time and extraction quality are major risks. | E/S/O | H | Pass |
| 192 | Discover optimizer rewrite rules from examples, admitting only separately validated rules. | Grows optimization knowledge without trusting a model; useful rule discovery may be prohibitively expensive. | E/S/O | X | Pass |
| 193 | Run small ABI conformance probes against the actual loaded foreign library before activation. | Detects environment/library mismatches missed at build time; probes cannot cover the whole ABI. | E/S/O | M | Explore |
| 194 | Provide exact accumulators with order-independent final rounding for reductions. | Allows reproducible parallel sums without fixing evaluation order; extra storage/arithmetic may be costly. | E/S/O | H | Keep |
| 195 | Offer stochastic rounding with randomness tied to logical operation identities. | Combines reproducibility with useful numerical noise; real target demand is unestablished. | E/O | H | Pass |
| 196 | Specify provenance-preserving pointer/integer round trips for native address manipulation. | Makes low-level assumptions explicit enough to lower safely; needs a rigorous optimizer-compatible model. | S/O | H | Explore |
| 197 | Bridge foreign exceptions through an explicit cleanup automaton. | Could support more C++/platform APIs safely; current typed boundaries and non-unwinding shims are simpler. | E/O | H | Pass |
| 198 | Generate versioned foreign ABI adapters with explicit field/semantic loss reports. | Reduces retained integration glue; structural ABI compatibility does not imply semantic compatibility. | E/S/O | H | Pass |
| 199 | Instrument unsafe/native adapters with provenance and bounds shadow state in diagnostic builds. | Tests trusted assumptions across the boundary; full native coverage and overhead are difficult. | E/S/O | H | Keep |
| 200 | Perturb allocation addresses and alignment within legal bounds during tests. | Finds hidden address/layout dependencies; failures need distinction from intentionally target-specific code. | E/S/O | M | Explore |

### 201–210: UI, media, and interaction libraries

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|---|
| 201 | A layout constraint library returns minimal contradictions and checked feasible solutions. | Makes responsive-layout failures actionable; this belongs above the general-purpose language. | E/O | H | Explore |
| 202 | Derive accessibility actions and visual controls from one typed command contract. | Prevents action drift across interaction modes; labels, focus, and usability still need product review. | E/O | M | Keep |
| 203 | Treat gesture recognition as competing claims with explicit commit/cancel ownership. | Prevents recognizers simultaneously owning one interaction; platform gesture rules complicate abstraction. | E/O | M | Explore |
| 204 | Transform rich-text positions across edits using checked position mappings. | Prevents stale selections and misapplied edits; conflict policy remains application-specific. | E/S/O | H | Explore |
| 205 | Track color space, transfer function, and alpha convention through image operations. | Prevents visually subtle composition bugs; conversions need authoritative numerical implementations. | E/O | M | Keep |
| 206 | Track sampling bandwidth and filter delay through resampling operations. | Detects aliasing-prone compositions beyond timestamp rescaling; real signals may violate declared spectral assumptions. | E/O | H | Explore |
| 207 | Compile DSP graphs with checked delay cycles and automatic latency compensation. | Simplifies correct low-latency media graphs; specialized scheduling and device constraints remain. | E/O | H | Explore |
| 208 | Track whether image orientation metadata has already been applied. | Prevents double rotations across decoders/transforms; too narrow for anything beyond a library type. | E/O | L | Pass |
| 209 | Check continuity obligations at animation interruption and retargeting points. | Avoids jumps despite valid endpoints; the desired physical/perceptual model must be specified. | E/O | H | Explore |
| 210 | Publish visual and accessibility state as one revisioned UI transaction. | Prevents assistive technology observing mismatched UI state; OS presentation timing remains external. | E/O | M | Explore |

### 211–220: Interoperability details not solved by generated Rust shims

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|---|
| 211 | Generate checked adapters for format-directed C variadic interfaces. | Removes one dangerous FFI class; avoid when a non-variadic API is available. | E/O | M | Pass |
| 212 | Model Objective-C ownership families and autorelease pools in generated bindings. | Makes platform SDK use less error-prone; ownership conventions and dynamic dispatch need careful import. | E/O | H | Explore |
| 213 | Carry Swift actor/executor isolation through an explicit cross-language adapter contract. | Preserves concurrency obligations during platform migration; stable interoperability is a substantial dependency. | E/O | H | Pass |
| 214 | Describe Linux ioctl payload/version negotiation and generate bounded adapters. | Reduces unsafe boilerplate in Exposé; kernel headers alone do not describe every semantic obligation. | O | H | Keep |
| 215 | Negotiate dynamic plugin interfaces using existential types tied to one loaded instance. | Prevents mixing types/handles from different plugin instances; dispatch and unloading remain complicated. | E/O | H | Explore |
| 216 | Preserve causal error identities across wrappers/processes and deduplicate repeated causes. | Prevents one root failure appearing as many unrelated failures; identity lifetime and disclosure need limits. | E/S/O | M | Explore |
| 217 | Infer candidate foreign callback contracts from traces, then actively seek counterexamples before human review. | Helps discover undocumented reentry/thread behavior; observed behavior must never become a proved universal contract. | E/O | H | Explore |
| 218 | Capture thread-local foreign error state atomically with the operation producing it. | Prevents reentry from overwriting errno-style failures; a small adapter discipline may suffice. | E/S/O | L | Pass |
| 219 | Import several IDLs into one checked interface model while reporting semantic mismatches. | Unifies Binder/Wayland/other service glue; a common model must not erase transport-specific rules. | E/O | H | Keep |
| 220 | Preserve macro-expansion dependency paths during translation so repairs identify the true generator input. | Makes repeated regeneration repairable; external macro/build systems may hide dependencies. | E/S/O | H | Pass |

### 221–230: Larger language-expression bets

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|---|
| 221 | Differentiate an effect-restricted numerical subset automatically. | Enables optimization/control/learning workloads; no current evidence justifies a core autodiff facility. | E/O | X | Explore |
| 222 | Provide probability distributions, conditioning, and likelihood as checked effects. | Makes statistical models executable; adds a large runtime with weak current product fit. | E/S/O | X | Pass |
| 223 | Execute declared relations in multiple input/output modes with termination limits. | Reuses one specification for forward and inverse queries; solver costs and failure semantics are awkward. | E/S/O | X | Explore |
| 224 | Add single-resumption algebraic effect handlers respecting linear ownership. | Makes user-defined control abstractions composable; significantly expands the current capability-call model. | E/S/O | X | Keep |
| 225 | Offer a synchronous reactive subset with statically checked causality between ticks. | Provides predictable control-loop semantics; likely a library/DSL rather than the whole language. | E/O | X | Explore |
| 226 | Provide law-checked bidirectional lenses for editable views of structured data. | Avoids hand-maintained read/write mappings; lossy projections need explicit conflict policy. | E/S/O | H | Explore |
| 227 | Allow gradual typing with precise blame tracking inside selected plugin modules. | Makes uncertain external data easier to manipulate; weakens Laser's checked-core advantage. | E/O | H | Pass |
| 228 | Support extensible variants with exhaustiveness checked against an explicit extension set. | Helps modular service/plugin ecosystems; closed enums plus unknown cases may be simpler. | E/O | H | Explore |
| 229 | Use negative type evidence to express the residual domain after heterogeneous filters. | Makes exclusion-based transformations more precise; decidable inference and understandable diagnostics remain difficult. | E/S | H | Explore |
| 230 | First-class modules package implementations with abstract associated types. | Enables interchangeable services without exposing representation; overlaps traits and risks redundant mechanisms. | E/S/O | H | Pass |

### 231–240: Speculative alternatives and deliberately rejected directions

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|---|
| 231 | Permit multi-resumption continuations only for duplicable state. | Enables backtracking/control abstractions; conflicts with linear resources and adds major semantic complexity. | E/S | X | Pass |
| 232 | Add a reversible-computation subset with explicit information destruction. | Offers unusual reasoning and potential specialized hardware uses; no credible present product payoff. | O | X | Pass |
| 233 | Type operations over homomorphically encrypted values and reject unsupported computations. | Could enable private outsourced computation; practical cost and actual workload demand are uncertain. | S/O | X | Explore |
| 234 | Compile restricted multi-party computations with explicit corruption thresholds. | Enables collaboration without revealing raw inputs; protocol/security engineering is a separate research program. | S/O | X | Explore |
| 235 | Make symbolic unknowns and constraint solving ordinary expression semantics. | Turns inverse problems into short code; unpredictable solving conflicts with the common development/runtime model. | E/S | X | Pass |
| 236 | Use indexed data constructors to refine types during pattern matching. | Expresses richer state/evidence relationships; could make agent inference and diagnostics harder. | E/S/O | H | Explore |
| 237 | Check trait coherence across dynamically loaded implementations. | Prevents late module loading from changing dispatch assumptions; restricts plugin extensibility. | E/O | H | Pass |
| 238 | Derive finite inhabitant counts and enumeration under explicit size bounds. | Helps exhaustive checks on small domains; combinatorial growth makes most real types unsuitable. | E/S/O | M | Pass |
| 239 | Provide constructive real-number values with demand-driven precision. | Avoids rounding error in selected computations; termination and cost are poor fits for these products. | E/S/O | X | Pass |
| 240 | Allow third parties to install typed sublanguage parsers into the compiler. | Integrates domain syntax; creates grammar/tooling fragmentation and a broad trusted extension surface. | E/S/O | X | Pass |

### 241–250: Deployment and composition

| ID | Candidate and new mechanism | Evaluation: benefit; main objection | Fit | Cost | Judgment |
|---|---|---|---|---|---|---|
| 241 | Check one component contract against explicit local/process/Wasm placements and generate the boundary code. | Makes isolation movable without rewriting application logic; failures, shared identity, and costs cannot be hidden. | E/S/O | X | Keep |
| 242 | Check rolling protocol upgrades against conversations already in progress. | Protects live sessions beyond static schema compatibility; retained versions and state combinations can grow. | S/O | H | Explore |
| 243 | Publish compatible multi-service upgrades through explicit version fences. | Prevents partially activated service sets; distributed atomicity needs availability/rollback policy. | S/O | H | Pass |
| 244 | Let loaded modules carry checkable proofs of a narrow security policy beyond bytecode type validity. | Reduces loader trust in code producers; proof generation and evolving policies are expensive. | E/O | X | Pass |
| 245 | Resolve dependencies against required behavioral laws in addition to version ranges. | Can distinguish safe upgrades from merely compatible signatures; laws are incomplete and hard to establish. | E/S/O | X | Pass |
| 246 | Deduplicate immutable installed code/data across applications under explicit sharing policies. | Reduces storage and resident memory; update isolation and side channels complicate sharing. | E/O | H | Pass |
| 247 | Compile deliberately reduced functionality for installations lacking optional authority. | Makes least-authority deployments practical; every reduced mode needs an explicit product contract. | E/O | H | Explore |
| 248 | Analyze service recovery dependencies for restart cascades and impossible recovery cycles. | Makes supervision topology reviewable; runtime dependencies can escape static models. | S/O | H | Explore |
| 249 | Check indirect cross-service authority paths for confused-deputy escalation. | Extends per-package authority analysis to composed deployments; principal/flow models must cover broker behavior. | S/O | X | Keep |
| 250 | Move eligible computations across heterogeneous cores under measured energy/latency policies. | Could improve battery life without changing results; migration, cache, and scheduling costs are hard to predict. | E/O | H | Pass |

### Ranked top ten

[inferred] After evaluating all 250: **45 Keep, 136 Explore, 69 Pass**.
Keep means worth retaining in the research pool, not 45 additions to the
language. The following ten have the best combination of consequential
property, plausible enforcement, and relevance across the target set. Their
order is a judgment, not a measured score; adjacent ranks are not precise.
All ten are H or X cost. Implementation expense has not screened out the
ambitious ideas.

| Rank | Candidate | Property worth buying | Cost | Likely home |
|---|---|---|---|---|
| 1 | 011 — Protocol-checked components | Correct conversation order and ownership across service boundaries | H | Types, generated bindings, runtime monitors |
| 2 | 041 — Information-flow control | Private information reaches only permitted destinations | X | Type/effect analysis plus trusted ingress/egress |
| 3 | 061 — Composable resource admission | Combined admitted work stays within reserved capacity | H | Linear library types plus runtime accounting |
| 4 | 021 — Honest cancellation outcomes | Cancellation never falsely implies an external action did not happen | H | Async API contracts and operation-state types |
| 5 | 161 — Compiler-guided construction | Agents build through a checked action space, including ownership state | H | Compiler/editor protocol |
| 6 | 241 — Checked component placement | Isolation boundaries can move without hiding new failure semantics | X | Component contracts, compiler, adapters |
| 7 | 101 — Crash-safe durable state | Recovery invariants compose across acknowledged persistence operations | X | Restricted storage API plus verification |
| 8 | 031 — Execution-context and lock checking | No prohibited sleeping/locking path in a constrained context | H | Context effects, lock requirements, native adapters |
| 9 | 081 — Device-memory ownership | CPU/device access obeys mapping, completion, and coherence rules | H | Native types and audited driver interfaces |
| 10 | 071 — Hibernatable tasks | Eligible workflows survive process removal and regain authority safely | X | Restricted continuations and persistence runtime |

#### 1. Protocol-checked components — 011

[inferred] Give a service endpoint a state: a subscription can be opened,
deliver updates, enter closing, and finish or fail. Sending/receiving consumes
one endpoint state and produces the next. Check the two ends against compatible
protocols; generate boundary code and monitors for foreign peers. Linear
resource handling is part of the conversation, not merely a schema field.

[inferred] **New delta:** current schemas describe payloads and resources
describe close ownership. Neither establishes legal multi-message sequences
or peer compatibility. Use this for snapback subscriptions, Exposé service
sessions, and exact2 host protocols. Start with binary finite-state protocols;
do not claim distributed deadlock freedom or eventual peer response.

[inferred] **First test:** encode a subscription and an Exposé-style resource
service using ordinary enums/wrappers and a protocol-checked variant. Inject
wrong-order messages, double replies, missing close, peer death, and mixed
versions. Reject the compiler feature if a normal library provides the same
checks and agent repair experience without pervasive runtime-only states.

[observed] [Singularity's channel-contract work][singularity] and
[FIDL's IPC/ownership design][fidl] establish relevant prior art. They do not
establish Laser's ergonomics or interoperability with Exposé's existing IPC.

#### 2. Information-flow control — 041

[inferred] Label sensitive values and their derived results. Track explicit
data flow and control-dependent disclosure. A permission to use the network
does not permit sending every value through it. Releasing protected information
requires a narrow, explicit declassification operation with authority.

[inferred] **New delta:** capability analysis says what code may invoke;
this says what information may reach an allowed invocation. That is valuable
when agents author Exposé services, exact2 applications, and snapback-backed
data flows. Ordinary secret-string wrappers do not cover implicit flows or
derived values. Start with one confidentiality policy and controlled sinks;
timing/cache channels and foreign behavior remain separate trust obligations.

[inferred] **First test:** a contacts/photo-like service that can legitimately
use network and logging, with seeded direct, derived, branch-based, and error
disclosures. Measure annotation burden and false positives against a taint
library and sink review. Narrow or reject if common useful code needs blanket
declassification or FFI invalidates most of the claimed protection.

[observed] [Jif][jif] is prior art for static information-flow analysis and
declassification. Applying it coherently to Laser's sharing, callbacks, and
target adapters is the research work.

#### 3. Composable resource admission — 061

[inferred] A task receives real reservations for a declared resource vector,
such as retained bytes, pending operations, and handles. Subtasks split and
transfer reservations; completion returns them. Admission fails or waits before
work expands. Reservation acquisition needs a deadlock policy, and shared or
foreign allocations must be charged explicitly or reported outside the bound.

[inferred] **New delta:** bounded loops, fixed pools, cost reports, and portable
evaluation meters do not bound the sum of simultaneously admitted work. This
proposal concerns capacity and ownership, with target-specific accounting;
it does not revive identical logical-step accounting across all backends or
promise hard real-time deadlines on ordinary hosts.

[inferred] **First test:** combine decode, upload, and prefetch work under one
budget, including cancellation, sharing, and delayed physical release. Compare
with an ordinary semaphore/allocator budget library. Keep the compiler role
only where it prevents permit duplication/leakage or uncharged retained work
that the library cannot prevent at acceptable cost.

[observed] [seL4 scheduling contexts][sel4-budget] provide prior art for
explicit CPU budgets and donation. Exposé's [memory-pressure proposal][expose-memory]
already motivates shared admission; the new Laser idea is checked composition.

#### 4. Honest cancellation outcomes — 021

[inferred] Make an effectful operation distinguish **not started**, **committed**,
and **outcome unknown**. Cancellation may stop waiting while leaving an external
operation unresolved. The caller must recover, query status, or use a qualified
idempotent retry rather than receiving a misleading generic cancellation result.
The resource remains accountable until its adapter retires it.

[inferred] **New delta:** structured cancellation and stable buffer retirement
are already proposed. Neither says whether a remote write, OS action, or durable
update happened. This is an application-visible commitment contract, not another
buffer-lifetime rule. It is useful in all three products.

[inferred] **First test:** a write whose acknowledgment can be lost, an OS
service action racing revocation, and a cancellable read as the easy control.
Cancel at every modeled phase. Reject any model that infers non-execution from
local task cancellation, or that hides an unknowable outcome. Prefer an ordinary
result/operation library if it gives the same enforcement.

[observed] [Tokio's cancellation-safety documentation][tokio-cancel] establishes
that cancelling/dropping asynchronous work can lose progress depending on the
operation. It does not by itself provide the proposed distributed commit contract.

#### 5. Compiler-guided construction — 161

[inferred] At an expression hole, expose legal construction actions based on
the expected type, remaining effects, accessible capabilities, and current
move/borrow state. Actions leave typed holes for unfinished children; they
cannot silently weaken the item's contract. Allow batched actions so the agent
does not pay a tool round trip for every token. Completed bodies still require
ordinary tests and behavioral validation.

[inferred] **New delta:** typed implementation tasks give context to an agent
that writes a body. Stable semantic patches validate edits after submission.
This proposal makes the valid next-action frontier available during construction
and incrementally tracks resources inside incomplete expressions. It is more
specific than adopting Zero's graph edits and does not require abandoning text
as Laser's stored representation.

[inferred] **First test:** matched body-authoring and repair tasks, comparing
text plus existing typed context, ordinary structural patches, and frontier
actions with the same model. Count correctness, total tokens, calls, latency,
and blocked useful constructions. Reject if preventing invalid candidates costs
more than repairing them or excessively limits useful search.

[observed] [Hazelnut][hazelnut] provides a typed structure-editor foundation.
The open Laser question is whether its ownership/effect-aware adaptation improves
the complete agent loop.

#### 6. Checked component placement — 241

[inferred] Declare components whose boundary already names message ownership,
authority, failure, cancellation, and permitted shared state. Select explicit
local, process, or Wasm placements, and generate the corresponding bindings.
The compiler rejects placements that cannot satisfy the contract; a local call
does not automatically become a failure-free remote call.

[inferred] **New delta:** existing target emission chooses how a program runs;
FFI connects independently authored boundaries. This moves an isolation boundary
inside an application while checking its semantic consequences. Exposé could
separate a service; exact2 could isolate an extension; snapback could relocate
a qualified client/device component. No automatic network partitioning is needed
for the first version.

[inferred] **First test:** one component deployed in-process and out-of-process,
then killed mid-request. Compare explicit hand-written IPC with generated glue,
including transfer copies, identity, reentry, startup, and errors. Reject if
placement requires opaque proxies that conceal costs or alters guarantees.

[observed] [Fabric][fabric] explored language-controlled computation/data
placement and information security. This is related prior art, not evidence
that arbitrary Laser code can be transparently distributed.

#### 7. Crash-safe durable state — 101

[inferred] Extend a restricted storage API with invariants spanning volatile
updates, durable publication, and recovery. A durability acknowledgment carries
an established obligation; a crash transfers reasoning to a recovery invariant.
Use a checked verification layer to establish the supported fragment, not a
`Durable<T>` wrapper that simply trusts callers.

[inferred] **New delta:** storage environment contracts and crash schedules
describe/test possible failures. This checks the program's invariant across
those failures compositionally. It complements the existing SQLite/TigerBeetle
proposals rather than counting their storage contracts again. It could give
snapback and Exposé services a much stronger persistence foundation.

[inferred] **First test:** a tiny transactional record store over one stated
durability model, with independent crash tests. Compare proof-assisted operations
against ordinary transactions and manually written invariants. Reject generality
claims if every caller must reason about raw device ordering, or if recovery
assumptions silently exclude important faults. Existing database libraries may
remain the right implementation substrate.

[observed] [Perennial][perennial] is prior art for machine-checked concurrent
crash-safety reasoning. It demonstrates a research route, not a low-cost Laser feature.

#### 8. Execution-context and lock checking — 031

[inferred] Signatures name context requirements such as may-sleep, interrupt
state, and held-lock classes. Acquiring a lock changes the available context;
calls must satisfy the callee's requirements. Check lock dependency order where
static information suffices, and retain explicit dynamic/foreign assumptions.

[inferred] **New delta:** no-allocation frame phases and a coarse `block`
effect do not establish lock-order or interrupt safety. This matters for Exposé
native components and selected high-performance runtime paths. It need not
complicate ordinary portable application code. Supporting Linux adapters does
not imply Laser is replacing Linux.

[inferred] **First test:** a small driver-style queue and a service locking
fixture with inversion, callback reentry, and a sleeping call under a spinlock.
Compare library lock tokens plus dynamic checking with compiler context rules.
Narrow if most real paths become unchecked because lock identity or foreign
requirements cannot be expressed.

[observed] Linux's [locking rules][linux-locking] and [lockdep][lockdep] describe
the underlying context and dependency hazards. Laser's candidate is to move
the expressible portion into checked call contracts.

#### 9. Device-memory ownership — 081

[inferred] A buffer transitions among CPU-accessible, mapped/submitted,
device-owned, completed, and CPU-synchronized states as required by its adapter.
Cache maintenance and device mapping are obligations distinct from keeping
the bytes alive. Safe access is permitted only in a compatible state; coherent
devices can discharge some transitions without physical cache operations.

[inferred] **New delta:** LLP 0001.008 already proposes stable I/O leases and
completion-based retirement. This adds physical address-space/coherency duties.
It can support Exposé device interfaces and native graphics/storage, with an
audited trust boundary to Linux/vendor code. It ranks lower if all relevant
memory remains behind foreign libraries and Laser never owns these transitions.

[inferred] **First test:** a noncoherent-device model plus one real supported
adapter, compared with a well-designed lease library. Seed missing sync,
premature CPU access, duplicate completion, and mapping teardown. Reject claims
that stable address, `volatile`, or a completion alone proves coherence.

[observed] The Linux [DMA guide][dma] distinguishes CPU/device mappings and
synchronization requirements. The new work is expressing and enforcing the
adapter's applicable protocol in Laser.

#### 10. Hibernatable tasks — 071

[inferred] At declared checkpoints, eligible continuations become durable
values: next logical operation, serializable locals, code/schema version, and
obligations for outstanding work. They can resume in a new process after
resources are explicitly rebound and authority revalidated. Raw pointers,
open stack borrows, live device buffers, and unqualified foreign handles cannot
be serialized as if they remain valid.

[inferred] **New delta:** frozen heaps store data; hot reload migrates designated
state; replay reproduces an execution. Here the language/runtime preserves an
eligible workflow's continuation for intentional process removal. Exposé could
release memory between events, and apps/services could resume long-lived work.
The property is not arbitrary native-stack capture or exactly-once external I/O.

[inferred] **First test:** a checkpointed transfer or sync workflow across
process death, code update, permission revocation, and lost acknowledgment.
Compare with an explicit persisted state machine and an existing durable-workflow
runtime. Reject if annotation/rebinding cost matches the manual state machine
without improving correctness or memory use.

[observed] [Temporal's history/replay model][temporal] is a useful durability
baseline. The specific Laser hypothesis is compiler-checked checkpoint eligibility
and explicit continuation state, not merely adding replay to tasks.

### Why these ten, and what to keep outside them

[inferred] The strongest shared direction is **checked composition at component
boundaries**: conversations, data flow, resources, commitment, and placement.
The proposals are separable experiments. Protocol checking can start without
information-flow analysis; resource permits can start as a library; cancellation
outcomes can start as explicit operation/result types. A shared interface model
may eventually connect them, but no all-or-nothing compiler project is proposed.

[inferred] Important smaller candidates remain: suspend-aware deadlines (007), constant-time
checking (042), revocation across suspension (051), loss-aware streams (065),
lazy validated data (125), type-constraint explanations (157), spec-ambiguity
questions (170), and exact parallel accumulators (194). Constant-time checking
and spec-ambiguity discovery were particularly close to the top ten. They lose
rank here because the former has narrower workloads and the latter has a less
credible bounded search strategy, not because their implementation is expensive.

[inferred] Many Pass entries are legitimate library or engineering techniques;
they do not earn a distinct Laser research program at this point. Many Explore
entries are follow-on mechanisms whose value depends on a selected larger idea.
That is why 250 candidates are useful as a search exercise but not as a roadmap.
The actual benefit and annotation/agent costs of all ten remain unmeasured.

[expose-architecture]: https://github.com/ccheever/expose/blob/354f968b0d51069be631cf817b408ee545c716a0/llp/0002-expose-os-architecture.rfc.md
[expose-broker]: https://github.com/ccheever/expose/blob/354f968b0d51069be631cf817b408ee545c716a0/llp/0021-capability-broker-and-system-service-model.rfc.md
[expose-memory]: https://github.com/ccheever/expose/blob/354f968b0d51069be631cf817b408ee545c716a0/llp/0050-memory-pressure-and-anti-jank-policy.rfc.md
[singularity]: https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/osr2007_rethinkingsoftwarestack.pdf
[fidl]: https://fuchsia.dev/fuchsia-src/concepts/fidl/overview
[jif]: https://www.cs.cornell.edu/jif/doc/jif-3.1.1/overview.html
[sel4-budget]: https://docs.sel4.systems/Tutorials/mcs.html
[tokio-cancel]: https://docs.rs/tokio/latest/tokio/macro.select.html#cancellation-safety
[hazelnut]: https://www.cs.cmu.edu/~comar/hazelnut-popl17/
[fabric]: https://www.cs.cornell.edu/Projects/fabric/
[perennial]: https://pdos.csail.mit.edu/papers/perennial%3Asosp19.pdf
[linux-locking]: https://cdn.kernel.org/doc/html/latest/kernel-hacking/locking.html
[lockdep]: https://cdn.kernel.org/doc/html/latest/locking/lockdep-design.html
[dma]: https://docs.kernel.org/6.16/core-api/dma-api.html
[temporal]: https://docs.temporal.io/tasks
