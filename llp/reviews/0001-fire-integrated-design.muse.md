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

---

## Re-review 2026-10-21 — full corpus including LLP 0001.018 (Laser v0)

**Reviewer family:** Muse
**Provider / runtime:** Muse Code, muse-wonder-full-1.0, interactive session (stone-cassiopeia)
**Date:** 2026-10-21 (America/Los_Angeles)
**Redacted:** no; repository design documents only
**Method:** six-lane parallel read of the `llp/current/` corpus plus spot-checks by this session; not blind, not a panel. This session did not author the design under review. No status is changed and no document is accepted; the author decides.

[observed] Scope read across lanes: LLP 0000, 0000.000, 0000.001, 0001,
0001.000–0001.018 (core specs 0001.002/003/004 read in full), 0002, 0004,
0005, 0006.024, 0006.035, 0006.037, 0006.040, samples of 0003, and prior
reviews including the Grok v0 review. Foundation remains empty; every
governing document remains Draft with `Implementer: none assigned`;
no Laser program has executed.

### Overall assessment

[inferred] Verdict: **revise and stay Draft — do not start v0 as specified
in LLP 0001.018.** Keep the destination (one exact-semantics language for
agent-authored application + systems code, with Pilot/lockstep evidence).
The center is sound; the breadth and the v0 sequencing are not. The single
most fatal flaw is not a type rule: it is that v0 can succeed on its own
gates (object-default subscription slice under Pilot) while never testing
the claims the project exists for — Rust-scale performance/layout control
over ~770k Rust LOC, and any measured agent advantage. Both core bets are
currently unearned by the corpus's own experiments.

### Strengths (keep)

- [observed] Intellectual honesty is exceptional and load-bearing: surrogate
  limits, `Pilot compared with Pilot exercises only the comparator`
  (0001.003/004 lockstep), falsifier/`Reject-when` tables, 5/12 novel-idea
  experiments KILLed (0006.024), holy grails retired (0004), and
  0001.017's self-indictment (`largest remaining risk is composition`).
- [inferred] The three-axis split — sharing form (`object`/`value`/`frozen`),
  storage policy (owned/region/managed/fixed), accountable resources —
  plus second-class borrows (0001.002 §8.3) and no ambient authority
  (§9) is the right shape and should survive any rescoping.
- [observed] Selective prior-art integration (0001.016: a
  `deliberately does not follow` column per system; libraries before syntax)
  and real hardware evidence where run (0001.013 GPU profitability honestly
  separated from eligibility).
- [inferred] Product anchoring with named oracles (exact2/snapback4, 0005's
  reproducible inventory) beats designing in the abstract — provided scope
  stops growing (Exposé OS currently has zero counted lines/budgets).

### Concerns, ranked

1. **CRITICAL — v0 is not minimal and tests the wrong pile first.**
   0001.018 claims `smallest Laser` yet fixes 35 decisions, enforces
   `every rule` of the covering spec, and bundles checker + Pilot + queries
   + Sunfish + JS + C + lockstep. The agent/performance tie-break (§1.1)
   lets the object default settle on TypeScript-shaped evidence before the
   Rust-shaped ceiling (95% of migration volume, 0005) can veto it.
   Independent Grok v0 review reaches the same `No` on sequencing.
   *Resolves when:* first executed slice is the systems subset
   (`value`/`frozen`/region/views/checked arithmetic via one compiled
   target shadowing a real Rust module), with the portable default
   explicitly revisable on a ceiling miss.
2. **CRITICAL — `agent-native` is the headline and the weakest evidence.**
   0001.016 §10: structured JSON used *more* tokens/time (60,790 vs 52,828;
   31.62s vs 30.23s), missed the 20% target, 12/12 both arms after audit;
   0006.037 shows ceiling effects with no compiler-derived retrieval tested;
   0006.040 co-design ran no training/tokenizer change. `Humans never read
   Laser` (0000.000) also conflicts with staying Rust-close for priors —
   familiar spelling, different meaning (`i53` default, identity equality,
   views die at `await`, profile-dependent unmarked `type`) is the exact
   prior-collision class 0001 Part 7 warns about.
   *Resolves when:* a matched repair comparison (Laser surface vs boring
   control) on the value-subset slices shows a win, or the claim is
   downgraded to hypothesis and query/Sunfish scope cut to what repairs use.
3. **HIGH — Composition, not any single mechanism (0001.017 §1–2).**
   Sharing × storage × reservations × scoped aggregates × cycle-breaks ×
   retirement may be harder to *use* than Rust lifetimes are to *spell*.
   Generics/captured authority (§9.4) lack a completed calculus, public
   syntax, and separate-compilation representation; dynamic dispatch is
   open. Two implementers would diverge here.
   *Resolves when:* §9.4 gets an owner + calculus or claims depending on it
   are downgraded; a handful of complete library patterns (subscription,
   cursor, async buffer) are written out and priced.
4. **HIGH — `No stored borrows` is unpriced against the Rust that must move.**
   Stored `&'a`, `dyn Trait`, tokio/`thread::spawn`, macro-heavy code hole
   out as `todo` (0001.004 §7.3); translator deferred to v1 while v0
   hand-translates 3 modules. Lexers/cursors/frame views — the cases that
   motivated regions/`#[scoped]` — are precisely stored-borrow cases, and
   the SQLite surrogate found no speed case for scoped syntax (0001.009).
   *Resolves when:* 2–3 borrow-retaining Rust modules are classified by
   hand (replacement form + copy tax per stored reference) before the
   checker freezes; `#[scoped]` in or out on that evidence.
5. **HIGH — Trap domain trades availability for soundness, unmeasured.**
   One trap invalidates the instance/process (0001.004 §1.1, 0001.016 §4.4);
   JS/Wasm then need workers/guards at every re-entry. Poor default for
   services/plugins/browsers without proven isolation; OTA modules fully
   trust their producer (0001.007) and Apple 2.5.2 acceptance is explicitly
   not guaranteed. *Resolves when:* failure-domain mechanism has an owner,
   a product-level availability measurement, or the portability claim is
   restated per-target honestly.
6. **HIGH — Toolchain/target scope exceeds any plausible team; core choices open.**
   One `laser` binary = compiler + Pilot + Sunfish + Chandler + translator
   (12 commands, 16 queries, 0001.003) with compiler language and C-vs-LLVM
   still undecided, budgets therefore unfalsifiable; §3.5 crams all evidence
   work into 30s/60s so overflow becomes `not_run` agents act on. GPU plan
   queries are specified for a backend that does not exist; AOT-TypeScript
   (0001.012) is a second runtime program (roots/ephemerons/barriers)
   whose own text undermines its premise; `ABI unstable, rebuilt together`
   contradicts shipping prebuilt npm artifacts.
   *Resolves when:* implementer + implementation language + one compiled
   target are named; AOT-TS, GPU, OTA/reload leave the v0 critical path.
7. **HIGH — Breadth dilutes the finish line.** 15 workload domains
   (0001.015 §5) rest on 3 probes + 2 follow-ups; adoption thresholds are
   deferred (`No numerical threshold is fabricated`, §6) so contracts are
   unfalsifiable as Laser claims; one pin/lease vocabulary is asserted,
   not shown, to serve page caches, game stores, media credits, and I/O
   buffers (0001.006/009/010); the 0001.015 panel `did not converge` and
   no human has ratified the draft. 48 prior-art sub-LLPs (0003) mostly
   converge on generic advice. *Resolves when:* workload RFCs are
   reclassified as non-blocking pressure tests (prior Muse review,
   still open) and thresholds exist for the 2–3 domains v0 actually serves.
8. **MED — Everyday data is underdesigned; perf is unmeasured.**
   Closed nominal records without projection/update, manual cycle-breaking
   vs TS convenience (0001.011); always-on traps + dynamic alias guards +
   dict-passing vs `maximum performance` (0000.000), ceiling resting on
   unmeasured bounded elision. `Querying a cost explains it without making
   it small` (0001.017). Two managed runtimes (JS GC + C RC) are built in
   v0 before either is justified. Lean (0002) is well-fenced (`blocks
   nothing`, 2-week kill rule) but purification fails on exactly the
   managed-graph/callback slice. Fire→Laser filename retention is a
   permanent citation tax.
9. **MED — Process is substituting for execution.** ~340k words, 7 commits,
   zero foundation documents, zero code, five decisions still reserved to
   the author (0001.018 §10). Prior reviews (Muse + Codex integrated,
   Grok v0) already asked for implementer/language, two-product scope,
   and target sequencing; all three remain open, which is the clearest
   signal the binding constraint is implementation capacity, not design
   knowledge. Novel-idea machinery (250 ideas → 1 unanimous `Fold now`,
   honest cancellation 0006.028) generates overlap faster than consolidation.

### Suggestions, in order

1. Decide and record: implementer, implementation language, goal ranking,
   Swift/Kotlin in-or-out, and a pre-stated stop condition (what M1 result
   would make improving Rust/TS tooling the better investment).
2. Re-cut v0: Pilot + checker + one compiled target (C) on the systems
   subset first; key-encoder-style shadow + one borrow-retaining module +
   subscription written in values/handles first. Defer JS emit, native
   objects/RC, `Unresolved`-as-resource, schedule search, Sunfish breadth.
3. Cut from the critical path (keep as research): AOT-TS runtime, GPU,
   OTA/hot-reload, IFC calculus, model co-design/training, Lean `proved`
   rung, Exposé-as-goal until inventoried.
4. Keep and fold now: honest cancellation/commitment outcomes as ordinary
   types, evidence ledger + lockstep (the actual differentiator is
   toolchain evidence, not language novelty), types-as-schemas.
5. Freeze new design documents until the re-cut slice executes; price the
   reversible surface choices (file-per-item, newline termination,
   `object`/`value` naming, `@r`) in the learnability lanes before a
   translator bakes them in.

### Open questions for the author

- Is the binding constraint design knowledge or implementation capacity?
- What evidence would make the project stop, stated in advance?
- Is the three-target exact-semantics contract a goal or a hypothesis —
  and if a hypothesis, what is its control arm?
- Who owns the §9.4 capture calculus and the failure-domain mechanism,
  and which milestone's claims block on each?

### Recommended next step

[inferred] Revise and stay Draft. Record the five reserved decisions,
re-cut LLP 0001.018 per Suggestion 2, and execute the systems-subset slice.
A second independent family has already reviewed v0 sequencing (Grok,
above) and converged on `No` as specified; further breadth review has
diminishing value until something runs.
