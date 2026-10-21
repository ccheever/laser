# Fire integrated-design review after the 0006 triage and experiments

**Reviewer family:** Muse
**Provider / runtime:** Muse Code, muse-wonder-full-1.0, interactive session
**Date:** 2026-10-21 (America/Los_Angeles)
**Redacted:** no; repository design documents only
**Method:** interactive repository review at the author's request; not blind, not a panel

## Provenance and limits

[confirmed] ccheever, 2026-10-21: asked what this reviewer thinks of the
design so far, what looks like a mistake, and what should change, then asked
for the feedback as a review document. This file is that one review, actually
provided in this session. No other family's input is recorded or implied.

[observed] Read in full or near-full for this review:
[LLP 0000](../0000-fire.explainer.md),
[LLP 0000.000](../0000.000-fire-goals.principles.md),
[LLP 0001](../0001-fire-language-design.rfc.md),
[LLP 0001.002](../0001.002-fire-language.spec.md) §§1–11 and its open
questions, [LLP 0004](../0004-holy-grails.research.md),
[LLP 0003.017](../0003.017-snapback4-quarry.research.md), the
[LLP 0006 index](../0006-novel-ideas.research.md) and most of its children,
[LLP 0006.024](../0006.024-novel-ideas-triage.decision.md),
[LLP 0006.035](../0006.035-top-ten-portfolio.decision.md), and
[LLP 0001.003](../0001.003-fire-toolchain.spec.md) in a version since amended,
with the amendments taken from LLP 0006.024's record rather than re-read
line by line. Not read in full: LLP 0001.004, LLP 0001.000/001/005–016,
LLP 0002, LLP 0005, the bulk of LLP 0003's children, and the experiment lane
reports, whose results are taken here from LLP 0006.024's summaries. Claims
depending on unread text are marked inferred and should be checked before
acting on them.

[observed] Disclosed involvement: this reviewer authored
[LLP 0006.016](../0006.016-crash-and-partition-schedules.rfc.md) through
[LLP 0006.019](../0006.019-spec-addressed-body-store.rfc.md) at the author's
request. It did not author the design under review. Of those four, the triage
and experiments have since withdrawn 0006.016 and 0006.017 and discarded
0006.019; this review agrees with those verdicts for the reasons recorded in
[LLP 0006.024](../0006.024-novel-ideas-triage.decision.md#results) and does
not relitigate them.

[observed] There is no Fire implementation. Nothing here establishes
compiler speed, runtime overhead, memory safety, or agent productivity.
This review changes no status and accepts no document; the author decides.

## Overall assessment

[inferred] Keep the destination and the center. Reprice the breadth.

[inferred] The strongest thing in the repository is not any single mechanism
but the loop that has been killing mechanisms: pre-registered experiments,
same-day spec amendments, withdrawals recorded with reasons. The center that
loop has converged on — one observation contract, per-claim evidence,
cross-target lockstep, and a review surface for humans who never read source
— is the right center for the stated goals. The weaknesses below are mostly
not in that center. They are in how much now surrounds it before it has ever
executed, and in two semantic choices (cycle strategy, trap domains) whose
costs land on exactly the application tier Fire most needs to win.

## Strengths

[observed] The evidence discipline is real, not decorative.
[LLP 0006.024](../0006.024-novel-ideas-triage.decision.md#results) records
twelve pre-registered lanes with continue / narrow / kill readings, spec
text withdrawn where an experiment failed (`bounded` schedule enumeration
after 0006.007; design change eleven after 0006.017), and lane verdicts read
down with stated numbers where the orchestrator disagreed. A design process
that can do that to its own favorite ideas is the project's best asset.

[inferred] The memory-model decomposition — sharing discipline, storage
policy, and resource lifetime as three separate decisions
([LLP 0001 §3.6](../0001-fire-language-design.rfc.md#36-simpler-ownership-than-rust));
second-class borrows as the single rule replacing lifetime annotations
([LLP 0001.002 §8.3](../0001.002-fire-language.spec.md#83-borrows-are-second-class-the-one-rule))
— is coherent and simpler than Rust's while keeping a systems path. It is
the right shape to falsify first, and Part 8 does falsify it first.

[inferred] The treatment of the outside world is unusually honest.
Capabilities are not claimed to sandbox foreign code; environment contracts
state what hosts may do, including durability outcomes
([LLP 0001.002 §9.1](../0001.002-fire-language.spec.md#91-capabilities-as-values));
the top-ten integration makes cancellation decline to certify non-execution
([LLP 0006.035 §1](../0006.035-top-ten-portfolio.decision.md#1-honest-external-operation-outcomes)).
Most language designs gesture at all three and specify none.

[observed] Scope fences that many new languages fail are held: Contract and
Quarry stay product interfaces rather than grammar
([LLP 0000](../0000-fire.explainer.md)); npm is reused rather than replaced
([LLP 0001 Part 10](../0001-fire-language-design.rfc.md#part-10-registry-npm-decided));
replica consistency and durability stay in product libraries
([LLP 0001.002 §15](../0001.002-fire-language.spec.md#15-determinism)).

## Concerns

### 1. Design output has outrun execution by a wide and growing margin

**Severity:** blocking, as a program risk rather than a design defect.

[observed] The corpus now holds 115 LLP documents, including eleven
workload RFCs under LLP 0001 (games, portable execution, TigerBeetle fit,
embedded databases, media, consumer apps, GPU, version control), over
forty LLP 0006 children and decisions, and roughly 3,600 lines across the
RFC and three specs. Against that: no implementer, no delivery date, and the
compiler implementation language still listed as a human decision in
[LLP 0001.003's open questions](../0001.003-fire-toolchain.spec.md#open-questions).
M0 has not run in Fire. Every experiment to date is in a host language.

[inferred] Host-language lanes can falsify tooling ideas, and have. They
cannot falsify the core bet — memory-policy composition plus agent repair
cost in actual Fire — and each additional RFC raises the sunk cost that will
resist revising the core when M1 finally speaks. The repository's own budget
rules cap documents in the working set but not the ratio of design to
execution, which is the ratio that now matters.

[inferred] What would resolve it: freeze new workload and research LLPs
until Pilot executes the M0 slice; record the implementer and implementation
language as decisions; treat further spec accretion as requiring the same
displacement discipline the working-set cap already applies to links.

### 2. The definition of success grew a third product before the first slice

**Severity:** major.

[observed] [LLP 0001 §8.4](../0001-fire-language-design.rfc.md#84-definition-of-success)
now requires Exposé's in-scope OS software alongside exact2 and snapback4,
and [§8.2](../0001-fire-language-design.rfc.md#82-milestones-and-falsifiers)
carries Exposé rows through the milestones. The goals document's conflict
rule — choose the smallest design that passes the current product slice —
is stated in
[LLP 0000.000](../0000.000-fire-goals.principles.md#tradeoffs-and-evaluation).

[inferred] Workload RFCs as pressure tests are valuable and mostly label
themselves conditional. Putting a third product, an operating-system
product, inside the completion criteria is a different act: it makes GPU
buffer leases, device retirement, and service lifecycle semantics
load-bearing in the core resource contract
([LLP 0001.002 §8.8](../0001.002-fire-language.spec.md#88-resources)) before
a subscription has compiled. Pressure tests should be able to fail without
failing the project.

[inferred] What would resolve it: return §8.4 to the two products; keep
Exposé and the workload RFCs as named pressure tests whose failures revise
the design but do not block the two-product finish line.

### 3. The corpus's own experiments keep favoring boring controls, and the core agent surface has not faced the same test

**Severity:** major.

[observed] Four independent results point one way. Structured JSON with
the same facts as prepared text passed the same 12/12 repairs at 15.1%
more median tokens ([LLP 0001 §8.3](../0001-fire-language-design.rfc.md#83-evaluation-and-adoption-criteria)).
Trace provenance was killed because `state` and `step` suffice.
Exhaustive schedule enumeration was killed in favor of seeded sampling.
Regeneration was killed because spec units did not determine bodies. All
four are recorded in
[LLP 0006.024](../0006.024-novel-ideas-triage.decision.md#results).

[inferred] The 0006 children were held to "beat the boring control or
die." The core query service never was: fourteen query kinds were
specified up front, and the toolchain draft itself asks which of them M1
actually uses so the rest can be deleted. The pattern in the evidence is
that agents mostly need fast checking, precise errors, and a familiar
surface, with elaborate agent-specific machinery earning its keep rarely
and narrowly (the narrowed survivors — effect transcripts as acceptance
oracles, the repeated-effect cost line — have exactly that shape).

[inferred] What would resolve it: apply the 0006 standard inward. Each
query kind and each piece of evidence apparatus in the core specs gets a
named boring control and a lane before M1 is built around it, or is cut to
the set M1 demonstrably uses.

### 4. The cycle strategy reintroduces manual memory management in application code

**Severity:** major; the semantic choice most likely to fail its own falsifier late.

[observed] Managed cycles are logically live until the program breaks an
edge; there are no weak references; native implementations are expected to
reference-count plus rely on explicit breaks, with orphan cycles found only
by allocator accounting
([LLP 0001.002 §8.7](../0001.002-fire-language.spec.md#87-cycles-retention-and-what-the-program-cannot-observe)).
Whether a weak handle enters the portable profile is explicitly deferred
until after M1 measures retention (same document, open questions).

[inferred] Breaking edges by hand is the work garbage collection exists to
remove, and the incumbents in the application tier never ask authors to do
it. M0 is the friendliest possible test of this choice: subscriptions,
where unsubscribe is already the domain operation. The workloads that will
punish it — retained UI trees, bidirectional entity graphs, caches with
back-references — appear in the inventory but not in any milestone before
the model is expected to harden at M2. That is selection bias in the
falsifier, and §8.1's own "ordinary work is ordinary" principle is what it
puts at risk.

[inferred] What would resolve it: add one non-subscription-shaped cyclic
workload to M1 (a retained graph with back-references suffices) and decide
cycle collection versus weak handles versus explicit breaks on its
measurements, before M2 locks target representations around the answer.

### 5. Traps invalidate the whole instance, and no recovery domain is designed

**Severity:** major for services and browser applications; minor for batch tools.

[observed] A trap cannot be caught in Fire and invalidates the affected
Fire instance; smaller failure domains require an enforceable host contract
that is specified as obligations, not as a mechanism
([LLP 0001.002 §10](../0001.002-fire-language.spec.md#10-errors-assertions-and-traps)).
Checked arithmetic, indexing, and assertions all trap in every build mode
([§6](../0001.002-fire-language.spec.md#6-numeric-semantics),
[§10](../0001.002-fire-language.spec.md#10-errors-assertions-and-traps)).

[inferred] The honesty is preferable to pretending a task boundary is
isolation. But the consequence for a long-lived application is that any
residual defect is a full restart with state loss — strictly worse than
Rust's per-task unwinding or the supervision model in the corpus's own
Erlang research ([LLP 0003.018](../0003.018-erlang-beam-elixir.research.md)),
which the design cites for other purposes but does not adopt. As more
checks become traps, the blast radius grows with them.

[inferred] What would resolve it: a designed, restartable failure-domain
mechanism (host-brokered domains with fresh state from trusted inputs, as
§10 sketches) promoted from obligation list to a milestone deliverable
before M4, with one product slice exercising restart under a seeded trap.

### 6. One semantics across native, JavaScript, and Wasm is the most expensive commitment and the least experimentally defended

**Severity:** major as cost; possibly right, currently under-argued.

[observed] The portable contract requires identical observable behavior
across a host-GC target, a reference-counted native target, and Wasm, with
lockstep as its conformance mechanism
([LLP 0006.020](../0006.020-cross-target-lockstep.rfc.md), incorporated).
Its visible costs already include `i53`/`size` as the application integers,
Unicode-scalar string order reimplemented over JavaScript's UTF-16 order,
and BigInt representation costs
([LLP 0001.002 §4.1](../0001.002-fire-language.spec.md#41-primitive-types),
[§7](../0001.002-fire-language.spec.md#7-strings-and-bytes)). M2 pairs two
compiled backends (direct JS emit plus C lowering) before either is proven
([LLP 0001 §8.2](../0001-fire-language-design.rfc.md#82-milestones-and-falsifiers)).

[inferred] Snapback4's own history is evidence in the other direction: it
retired its second implementation and shares one core through Wasm
([LLP 0003.017](../0003.017-snapback4-quarry.research.md#one-semantics-two-hosts)).
A "Wasm-first, one additional target when measured" arm has never been run
against the three-target commitment. Lockstep makes divergence *findable*;
it does not make maintaining three representations of one heap model cheap,
and it constrains every future optimization on every target.

[inferred] What would resolve it: sequence one compiled target through M3
and let its measured gaps choose the second, or run the Wasm-first arm as
an explicit Part 8 control with a stated margin the three-target design
must beat.

### 7. Conceptual complexity is unbudgeted, and one load-bearing analysis is openly unfinished

**Severity:** major, compounding concerns 1 and 3.

[observed] An author writing an ordinary function must now place it in:
three declaration forms, four storage policies with a legal-combination
table, decomposable profile restrictions, second-class views with scoped
aggregates and reservations, unique resources with handles, leases, and
retirement states, six effects, lexical capability provision, and
refinements. Captured-authority tracking — on which package-ceiling claims
rest — is described as required properties, "not a completed capture
calculus," with syntax and inference rules deferred
([LLP 0001.002 §9.4](../0001.002-fire-language.spec.md#94-captured-authority-and-delegation)).
[LLP 0000.000 §1](../0000.000-fire-goals.principles.md#1-extremely-agent-native)
asks for "a small, coherent model" practical to carry in context.

[inferred] Each mechanism individually traces to a workload. Jointly the
model is Rust-sized, and the repository budgets words, files, and checks
but not concepts-per-function. An unspecified capture calculus inside a
specification is also a schedule risk disguised as a paragraph: it is a
research project, and package-ceiling language elsewhere in the specs
already spends its results.

[inferred] What would resolve it: a complexity ledger beside the existing
budgets (concepts required to author and check the M0/M1 slices, counted
honestly); everything without an M0–M3 workload — GPU and device contracts
in particular — moved from the core spec to adapter/library documents; and
§9.4 either given a calculus with an owner or downgraded so no claim
depends on it.

### 8. Smaller surface risks worth testing while they are cheap

**Severity:** minor individually; cheap now, expensive later.

[observed] One item per file with tool-assigned identities, formatter
write-back of inferred annotations, newline statement termination with no
`;`, and `match` as the only conditional-binding form are all Draft choices
the language spec itself lists as reversible
([LLP 0001.002 §§2–3 and open questions](../0001.002-fire-language.spec.md#open-questions)).
[LLP 0001 Part 7](../0001-fire-language-design.rfc.md#part-7-the-training-data-problem-the-main-risk)
warns against familiar syntax with silently different behavior.

[inferred] File-per-item layout is untested against git workflows and
against agents' file-shaped training priors; the small syntax divergences
from Rust are exactly the prior-collision class the Quarry authoring
experiment measured for subset boundaries
([LLP 0003.017](../0003.017-snapback4-quarry.research.md#the-authoring-experiment-grammar-as-checker)).
The learnability lanes already dispatched are the right place to price
these; the risk is only that they get priced after the translator and
corpus have baked them in.

## Suggestions, in the order I would do them

[inferred] First, execute: name the implementer and implementation
language, build Pilot for the M0 slice, and freeze new design documents
until it runs. Second, de-scope §8.4 back to two products and reclassify
the workload RFCs as non-blocking pressure tests. Third, add the cyclic
non-subscription workload to M1 and settle the cycle strategy on its
evidence. Fourth, run boring-control lanes for the core query kinds and
cut the list to what M1 uses. Fifth, sequence one compiled target. The
failure-domain mechanism and the capture calculus each need an owner and a
milestone, or an explicit downgrade of the claims that spend them.

## Open questions for the author

[inferred] What evidence would make the project *stop* — is there an M1
result after which improving the incumbents' tooling is declared the better
investment, stated in advance? Is the three-target contract a goal or a
hypothesis, and if a hypothesis, what is its control arm? Who owns the
capture calculus, and which milestone's claims are blocked on it? And the
question underneath several concerns above: is the binding constraint on
this project design knowledge, or implementation capacity? The corpus
currently optimizes hard for the first.

## Recommended next step

[inferred] Revise and stay Draft. No document here is ready to accept, and
this review does not ask the author to accept that judgment; it asks for
three recorded decisions — implementer and language, two-product scope,
target sequencing — and one added M1 workload (cyclic, non-subscription).
A second independent family reviewing the same snapshot would be worth
buying before the scope decision, since concerns 1, 2, and 6 are judgment
calls this single interactive review cannot settle.
