# LLP 0006 novel-ideas triage review — GPT

**Reviewer family:** GPT
**Provider / runtime:** OpenAI Codex CLI 0.163.0; gpt-6-astra; model_reasoning_effort max; sandbox read-only
**Date:** 2026-10-20
**Redacted:** no
**Method:** cli-runner

[observed] One actual blind review from this family is preserved below,
unabridged, with line-end whitespace normalized. The reviewer was asked to
triage the 24 proposals under [LLP 0006](../0006-novel-ideas.research.md)
into incorporate now, experiment, set aside, or discard, and to propose spec
and design changes. The orchestration session (Claude, Fable 5.1) recorded
its own verdicts to a hashed file before reading this response and is the
author of the resulting decision, [LLP 0006.024](../0006.024-novel-ideas-triage.decision.md);
it is not counted as a second blind seat in this artifact. The reviewer saw
no output from the orchestration session. Links inside the response use the
reviewer's absolute workspace paths as it wrote them. Reviews are advisory
and do not accept or reject any LLP.

Command: `codex exec -m gpt-6-astra -c model_reasoning_effort="max" -s read-only -o <file> - < <prompt>`, run from the repository root with the working tree as of the input hashes below. The prompt pointed the reviewer at repository files rather than inlining them; the reviewer read them itself.

## 2026-10-20 — pass 1

**Prompt SHA-256:** `ab60861f8240163693c9c9620742e278c694082bf8faa348992037f2ddc2f16f`
**Response SHA-256:** `cbeb4329e53156fac71b0c36f1f10bcd746decc7d3162d6cb6c7134ccdb95a98`
**Runner exit:** 0
**Elapsed seconds:** 721 (start 2026-10-20T23:29:46Z, end 2026-10-20T23:41:47Z)
**Tokens used (reported by the runner):** 162,792
**Input:** [prompt](#pass-1-review-prompt) and [input files](#pass-1-input-files)

[observed] Unabridged reviewer response follows.

---

I recommend **five narrowly scoped design incorporations, twelve experiments, five deferrals, and two discards**. The strongest opportunity is a common foundation for compiler queries, migration evidence, replay, and target comparison. No proposal yet justifies a general storage solver, incrementalization engine, or new portable metering semantics.

All verdicts and recommendations below are **[inferred]**. Confidence means confidence in the triage decision. Product evidence comes from the repository documents; I did not reproduce their measurements.

1. **The verdicts are:**

A = incorporate into the design now; B = experiment; C = set aside; D = drop. The A decisions have the explicit limits described below.

| Sub-LLP | Short name | Verdict | Confidence | Reason |
|---|---|---:|---:|---|
| 0006.000 | State-dependent facts | B | 0.82 | A small comparison against opaque version tokens can establish whether compiler assistance prevents enough additional stale-state mistakes to justify its machinery. |
| 0006.001 | Automatic incremental computation | B | 0.72 | Avoiding repeated computation has substantial upside, but a restricted library prototype must establish the benefit after maintenance, failure handling, and retention costs. |
| 0006.002 | Typed implementation tasks | A | 0.94 | Make compiler context available during incomplete edits, extending the query service with an explicit distinction between known facts and outstanding obligations. |
| 0006.003 | Behavioral change contracts | B | 0.89 | Concrete change witnesses could improve review and repair, but the proposed interface must beat ordinary differential testing and shrinking. |
| 0006.004 | Edit-aware optimization | C | 0.96 | There is no measured optimization-induced invalidation problem yet, and Pilot plus ordinary development and release policies are cheaper controls. |
| 0006.005 | Data representation search | C | 0.88 | Coordinated data-structure optimization is valuable, but automated search needs a measured bottleneck that existing containers or manual changes cannot cheaply address. |
| 0006.006 | Planned remote effects | C | 0.92 | Start with ordinary batching libraries when a product service actually supplies the required consistency, cancellation, and batching contracts. |
| 0006.007 | Adversarial schedules | B | 0.91 | Schedule exploration directly attacks the M0 semantic risks, although legal choices come from operation contracts and execution rather than an effect row alone. |
| 0006.008 | Trace provenance | B | 0.78 | Short causal answers may reduce debugging turns, but their usefulness and recording costs remain unmeasured. |
| 0006.009 | Specification strength | B | 0.94 | Trivial-body challenges directly test the artifacts humans rely on, provided the result never becomes a certificate of specification completeness. |
| 0006.010 | Shadow oracles and evidence | A | 0.95 | Make the existing migration comparisons and their revision-bound evidence queryable, using fixture comparisons first. |
| 0006.011 | Derived authority manifests | A | 0.92 | Conservative authority-use reports belong beside compiler diagnostics, while approved grants remain independently authoritative. |
| 0006.012 | Frozen-heap snapshots | C | 0.89 | The documents establish no decoding bottleneck large enough to justify a heap format, validation machinery, retention costs, and target-specific access strategies. |
| 0006.013 | Portable evaluation budgets | C | 0.93 | Fire IR fuel would not automatically preserve Contract or Quarry metering and would add observable semantics that optimizations must maintain. |
| 0006.014 | Regenerate, don’t maintain | B | 0.75 | Regeneration deserves a controlled migration experiment, but agent-only source does not establish that implementations are disposable. |
| 0006.015 | Latent wins | A | 0.93 | Fold complete-input test caching into Kiln; the other six suggestions receive no blanket adoption. |
| 0006.016 | Crash and partition schedules | B | 0.89 | Crash exploration serves preservation of stored product data and can be tested against incumbent adapters before Pilot exists. |
| 0006.017 | Solved storage | B | 0.74 | First measure how often storage choices are truly interchangeable and whether ordinary allocation optimization already captures the benefit. |
| 0006.018 | Production replay capsules | B | 0.82 | Replay could shorten deployed-defect repair substantially, but capability return values alone omit starting state and some foreign behavior. |
| 0006.019 | Spec-addressed body store | D | 0.88 | Its useful parts are ordinary candidate retrieval and reuse, while exact specification hashes and mutation thresholds supply no additional correctness guarantee. |
| 0006.020 | Cross-target lockstep | A | 0.98 | Product-test differential execution makes an existing conformance requirement operational and directly addresses divergence documented in the product research. |
| 0006.021 | Effect transcripts | B | 0.85 | Recorded finite examples might reduce test-porting work, but cannot replace generators, quantified properties, or assertions outside the recorded projection. |
| 0006.022 | Disjoint-cone integration | D | 0.96 | Invalidation cones computed on a base revision do not justify intersection-only integration when an edit introduces dependencies. |
| 0006.023 | Derived cost shapes | B | 0.87 | Reports about scans and repeated capability calls could catch expensive agent mistakes cheaply if unknown costs remain explicit. |

2. **For each A, I would make these concrete changes.**

- **0006.002 — incomplete-state queries and bounded implementation tasks.** Extend [Toolchain §2.3](/Users/ccheever/projects/fire/llp/0001.003-fire-toolchain.spec.md:105) and Language §§3.1, 12 with an editor state that distinguishes complete, incomplete, and invalid items. A whole-function hole exposes its declared signature and outstanding obligation; it cannot produce a successful execution claim. Return revision-bound context, allowed effects, ownership obligations, actual callable interfaces, relevant tests, and explicitly omitted or unknown context. Support the same response for editing an existing body.

  This belongs in the compiler because it owns the distinction between a declared constraint and a checked fact. Retrieval ranking, prompting, and model execution remain external. Design this before clients compensate for the current rule that queries reject unchecked files.

- **0006.010 — fixture comparisons and evidence records.** Extend [Targets §§7.2–7.5](/Users/ccheever/projects/fire/llp/0001.004-fire-targets-interop-and-migration.spec.md:210) and Toolchain §§4.1, 5.2 with a comparison description naming the incumbent, candidate artifact, adapter, observation relation, fixtures, and tool versions. Expose current and stale results through the existing query/audit surfaces.

  Record evidence **per claim**, allowing tests, proofs, and trusted assumptions to coexist; there is no universally “strongest” status for an item. Kiln must own invalidation against exact artifacts. Product adapters and oracles remain ordinary test infrastructure, and handwritten adapters are sufficient initially. Sampled production shadowing and universal shim generation are outside this A.

- **0006.011 — derive usage, preserve approved authority.** Extend [Toolchain §§5.1–5.2](/Users/ccheever/projects/fire/llp/0001.003-fire-toolchain.spec.md:257), Language §9, and Targets §5 to distinguish approved grants, conservatively inferred possible use, and foreign assumptions. Begin with capability kinds, lexical origins, and readily established literal restrictions; report unknown arguments conservatively.

  This belongs with the checker’s transitive capability information. A library cannot independently establish that whole-program account. Formatting or deriving a footprint must never silently broaden the approved grant. General URL/path refinement analysis can wait.

- **0006.015 — adopt §6, sound test caching.** Make eligibility and complete keys explicit in [Toolchain §4.1](/Users/ccheever/projects/fire/llp/0001.003-fire-toolchain.spec.md:218). Include test assertions, fixtures, fake implementations, seeds and schedules, starting state, relevant implementation dependencies, runtime/target identity, and trusted assumptions. Absence of `nondet` is insufficient by itself. Start at existing package/artifact granularity.

  Cache validity belongs in Kiln because it governs which result applies to which build. This is ordinary engineering already implied by the draft, with missing correctness details. The remaining six ideas stay separate: generated codec tests can use libraries; claim references do not prove invariants; automatic versioning, telemetry, and comptime need their own justification.

- **0006.020 — target comparison as an ordinary test mode.** Extend [Targets §1](/Users/ccheever/projects/fire/llp/0001.004-fire-targets-interop-and-migration.spec.md:24) and Toolchain §§3.2, 6 with a versioned portable observation projection, shared fake scripts, target-specific evidence, and reproducible mismatch reports. Add product tests to the dedicated language conformance corpus. A claimed portable target rejecting a required test is an unmet support claim, not a passing skip.

  Compiler lowering must be validated by the toolchain. Run a small affected slice within the development budget and larger matrices asynchronously. Pilot-versus-Pilot comparisons validate the comparator only. This design can be fixed now; target evidence begins when a second evaluator exists.

3. **These are the smallest experiments I would fund for the B proposals.**

Run the early screens sequentially around existing slices; none should become an additional prerequisite for M1. Fix acceptance thresholds and held-out cases before evaluating candidates. “Kill” below means stop investing in the proposed additional machinery.

- **0006.000 — before a compiler.** Model two collections with insertion, removal, reorder, alias mutation, suspension, and identity/version reuse. Compare ordinary checks, an opaque-token library, and a small local-analysis prototype. Measure missed stale uses, false rejection, repair effort, checks, and analysis time. **Kill compiler support** if the token library provides equivalent protection and complete task cost, or if the analysis accepts an invalid token use.

- **0006.001 — before a compiler.** Find one actual, repeatedly recomputed keyed transform; implement only map/filter and an integer aggregate through library maintenance rules. Compare full recomputation and a competent manual incremental implementation across real update mixes, deletion, bulk replacement, and overflow. Measure CPU, latency, retention, and authoring effort. **Kill** if weighted workload savings disappear after bookkeeping, memory exceeds the chosen budget, or manual maintenance is equally cheap to author.

- **0006.003 — before a compiler.** Take one decoder change with an independently specified allowed difference and seeded unrelated regressions. Compare ordinary differential tests with a standard shrinker against the proposed allowed-change report. Measure regressions detected, replay validity, and repair/review time. **Kill the additional interface** if it provides no benefit over that control or produces misleading equivalence claims. Stateful Pilot comparison is a later extension.

- **0006.007 — before a compiler; integrate after Pilot.** Use an executable subscription model or instrumented incumbent slice with two pending operations, one cancellation, and a finite event horizon. Compare scripts, random scheduling, and exhaustive scheduling at equal time budgets. Measure independently seeded defects found, invalid scenarios, and replay size. **Kill enumeration machinery** if it adds no defect yield within 30 seconds over a scheduler library, or useful bounds already explode. Bound total events and outcome domains, not just simultaneous completions.

- **0006.008 — cheap screen before a compiler; decisive implementation test needs Pilot.** Give matched repair tasks truthful, manually prepared dynamic slices for a few async failures. Compare with trace plus state/step access. Measure correct repairs, turns, tokens, and time. **Kill** if even these ideal answers do not help. If they do, implement only “last write” and “why this event” in Pilot and measure replay/recording costs before attempting general “why not.”

- **0006.009 — before a compiler.** Apply a fixed set of type-valid trivial and domain-specific mutants to an incumbent codec and subscription suite, alongside deliberately weakened suites and legitimately constant functions. Compare findings with ordinary mutation testing and held-out defects. Measure useful weaknesses exposed, false alarms, and runtime. **Kill the specialized feature** if it adds no useful signal within the test budget. Report surviving mutants and missing observations; never emit `tested (strong)` as a general assurance.

- **0006.014 — before a compiler for the workflow; repeat on Fire later.** Choose one codec and one stateful helper. Compare repeated regeneration with repair under the same frozen requirements and independent held-out oracle. Include a behavior change and a mechanical API change, with a codemod control for the latter. Measure escaped defects, total generation/repair cost, and performance. **Kill default regeneration** if it loses to repair or codemods, or its apparent savings depend on weakening the oracle. Keep accepted bodies reproducibly stored.

- **0006.016 — before a compiler.** Start with append/acknowledge/replay behind the existing storage boundary, one crash, and a small finite operation sequence. Model only durability outcomes the adapter permits. Compare scripted tests and ordinary fault injection with enumeration. Measure extra defects found, false alarms, and time. **Kill generalization** if the storage contract cannot be modeled faithfully or no additional defects are found at equal cost. Add partitions only after this succeeds.

- **0006.017 — paper screen before a compiler; checker/backend needed for the final decision.** Inspect the M0 slice’s private declarations and enumerate genuinely equivalent choices, preserving identity, alias mutation, failures, and resource behavior. Manually implement the promising alternatives and compare against ordinary escape/allocation optimization. Measure eligible declarations, memory/copies, repair effort, and choice stability after edits. **Kill the solver** if few useful alternatives survive, normal optimization captures the gains, or the winning choice changes unpredictably. Only then measure solver latency in Fire.

- **0006.018 — before a compiler for recording feasibility; Pilot plus a compiled target for Fire validation.** Record one incumbent request path from a reproducible initial state, including callback order and observable foreign mutations. Induce malformed input, late completion, and cancellation; replay without the live service. Measure fidelity, recording overhead, captured bytes, and repair cost. **Kill or narrow** if supposedly complete recordings fail exact replay or useful coverage requires unaffordable capture. Explicitly truncated or redacted recordings receive no complete-replay claim.

- **0006.021 — before a compiler.** Record one incumbent module’s finite example tests through a small adapter. Compare transcript-only acceptance with the original assertions on held-out semantic mutants and harmless refactors. Measure lost fault detection, false failures, adapter work, and saved test-porting work. **Kill conversion of an assertion class** if it loses detection; stop the broader proposal if the safely convertible subset saves little. Preserve property generators, compile-failure tests, retention checks, and independent models.

- **0006.023 — before a compiler.** Build a small analyzer over representative Rust/TS functions or a throwaway IR. Include indirect calls, string operations, iterator helpers, nested inputs, and capability calls inside loops. Compare its change reports with a simple loop/effect lint and measured growth on held-out cases. **Kill the richer analysis** if most useful code becomes unknown, benign edits create frequent warnings, or the simple lint catches the same regressions. Fire integration later needs checked IR, not Pilot execution.

4. **I would drop these two standalone proposals.**

- **0006.019 — spec-addressed body store.** The document correctly requires local rechecking and local oracle acceptance. With that safeguard, the store is a candidate cache. Ordinary retrieval in 0006.002 and shared libraries already provide the useful reuse mechanisms. Exact keys incorporating tests, contracts, nominal types, and dependencies also miss much merely similar code; loosening those keys becomes retrieval again.

  The proposed strength threshold cannot establish that reuse is safe: killing trivial mutants and exercising all enum variants does not eliminate specification gaps. Fold candidate reuse into ordinary context retrieval and remove the separate store/threshold design. Waiting for more components does not create a distinct core responsibility.

- **0006.022 — intersection-only integration.** Consider a base where `f` does not call `g`. Edit A makes `f` call `g` and passes its tests against the old `g`; edit B changes `g`. Their base-graph cones can be disjoint, yet A’s test result is stale in the composition.

  Recompute the dependency graph for the composed sources and validate every reused artifact’s complete key. That is sound ordinary caching, already covered by 0006.015. The four-way behavioral comparison can remain an optional feature of 0006.003. Drop the separate integration guarantee because correcting it removes its claimed shortcut.

5. **I would merge the following machinery and keep these conflicts explicit.**

- **0006.003, .010, .020, and .021:** one comparison description and result format, with different baselines: previous revision, incumbent, other target, or recorded expectation.
- **0006.007 and .016:** one exploration/shrinking engine with separate delivery, storage, and network models; durability and replica invariants remain product-owned.
- **0006.008 and .018:** shared replay inputs and event identities, with production capture treated as an additional implementation requiring evidence.
- **0006.002 and .014:** regeneration is a client of the ordinary implementation-task interface; candidate reuse from .019 fits there too.
- **0006.005 and .017:** share eligibility rules for private representation changes; default inference and workload-driven search remain different experiments.
- **0006.004, .015 §6, and the valid residue of .022:** one dependency/key model; adaptive optimization starts only after ordinary caching is measured.

The substantive conflicts are:

- Several children retain the older `Shared`/`Cell` assumptions. In particular, .007 assumes forbidden cell reentry, while the current language permits object reentry. This changes which schedules are defects.
- .013 makes logical charges observable, restricting transformations contemplated by .001, .005, and .017 unless those charges are preserved.
- .021’s source-test retirement can erase assertions absent from the projection; .009 cannot certify that this loss is harmless.
- .006 can reduce physical messages while preserving linear logical work and bytes, so .023 must report those costs separately.
- A deterministic trace can supply reproducible execution counts for .004/.005; it does not supply target runtime hotness, cache behavior, or memory costs.

6. **These are the ten design changes I would prioritize.**

1. **Define the observation and replay contract precisely.** [Toolchain §3.2](/Users/ccheever/projects/fire/llp/0001.003-fire-toolchain.spec.md:182) mixes portable events with representation-sensitive measurements and says equality is “modulo redaction.” Compare permitted underlying values before redaction; otherwise report missing evidence. Specify logical identity correspondence and keep measurement assertions separate. This enables several proposals without several incompatible trace formats.

2. **Correct the assumption that one IR prevents semantic divergence.** The toolchain summary makes that claim; the targets draft itself requires differential evidence. Keep independent language fixtures and product oracles alongside Pilot. Shared frontend or IR bugs can make every backend agree incorrectly.

3. **Resolve lifecycle contradictions before extending simulation.** [Language §11](/Users/ccheever/projects/fire/llp/0001.002-fire-language.spec.md:542) promises no callback after close returns, yet says unsubscribe during snapshot delivery takes effect on the next notification. Specify the case where listener A closes listener B before B’s current-turn delivery. Also repair the §17.1 example that returns a scope handle from a scope that has ended.

4. **Define legal environmental choices at capability operations.** Effect rows identify broad behavior, not legal completion orders, callback reentry, durability, or finite exploration domains. Keep operation models in adapters/libraries, with runtime hooks sufficient for testing. A crash must discard volatile state without pretending normal scope cleanup occurred.

5. **State a conservative boundary for observation-stable computations.** Empty effects do not establish purity when object handles expose mutable reachable state. Facts and incremental computation should initially accept deeply immutable inputs or explicit exclusive access, treating unknown callbacks and foreign writes conservatively.

6. **Make transfer safety transitive and representation optimization private.** [Language §8.1](/Users/ccheever/projects/fire/llp/0001.002-fire-language.spec.md:333) permits values containing object handles, so §11.1’s claim that values are transferable by construction is insufficient. Check contained handles, closures, and resource affinity recursively. Separately, provide private abstraction boundaries where layout can change while identity, equality, failures, and public storage contracts remain fixed.

7. **Separate intent from implementation-derived evidence.** Human review of specifications does not make bodies fully determined by those specifications. Preserve canonical bodies, independently supplied requirements, scoped evidence, and explicit unknowns. An unsafe invariant pointing to a test is still an assumption unless the required property is actually established.

8. **Make incomplete queries useful while keeping grants authoritative.** Adopt .002’s partial-information contract and .011’s declared-versus-derived distinction. A body-only implementation task must not silently widen its allowed effects, authority, or acceptance tests to make a candidate pass.

9. **Define reuse against current composed inputs.** Extend cache keys as described for .015, and distinguish checking dependencies from execution dependencies. A caller may need only a callee interface for type checking while its test result depends on the callee implementation. Reconstruct those dependencies after composition.

10. **Bound compiler analysis and preserve product metering explicitly.** Reconcile Language §6’s check-elision obligation with Toolchain §4.2’s low-optimization modes: specify supported analyses and effort limits, retaining checks whenever justification is unavailable. Ordinary sound range analysis should not require a separate heavyweight proof project. Preserve Contract/Quarry charges through explicit product operations; keep general Fire fuel deferred.

7. **My top five by expected value toward the four goals are:**

1. **0006.010 — Shadow oracles and evidence:** directly supports the migration volume while making preserved behavior and unfinished work inspectable.
2. **0006.002 — Typed implementation tasks:** targets the documented context cost and improves the agent loop without depending on a sophisticated optimizer.
3. **0006.020 — Cross-target lockstep:** addresses a demonstrated failure mode and makes the one-language, multiple-target claim testable.
4. **0006.009 — Specification strength:** cheaply challenges the tests and contracts that become especially important when humans do not review source.
5. **0006.007 — Adversarial schedules:** tests the cancellation, reentry, and lifetime interactions that can invalidate the first application design before much compiler work accumulates.
---

## Disposition

[observed] The response was read in full by the orchestration session after
its own verdicts were recorded. Agreements, disagreements, and how each was
resolved are in [LLP 0006.024](../0006.024-novel-ideas-triage.decision.md).
Single-seat claims about defects in the current drafts were checked against
the spec text before being carried into that decision.

## Input provenance

[observed] The reviewer read the working tree, including uncommitted changes.
Every file the prompt named is listed with its SHA-256 and modification time
at launch. No listed file changed between launch and completion.

## Pass 1 review prompt

```text
You are one of two independent reviewers. The other is a Claude model. You will not see its answer and it will not see yours until both are finished. Do not spawn agents, clone anything, run remote commands, or edit files. Read only. Work from the files in this repository (the current working directory).

Context. Fire is a programming language in the design phase. No compiler exists. Its concrete goal is to replace Rust and TypeScript in two products, exact2 and snapback4. Read, in this order:

- rules/RULES.md and rules/NOT-DOING.md (the scope fence)
- llp/0000.000-fire-goals.principles.md (the four goals)
- llp/0001-fire-language-design.rfc.md (the design RFC)
- llp/0001.002-fire-language.spec.md (language spec draft)
- llp/0001.003-fire-toolchain.spec.md (toolchain: compiler query service, Pilot, Kiln, Forge)
- llp/0001.004-fire-targets-interop-and-migration.spec.md (targets, interop, migration)
- llp/0005-two-product-inventory-and-plan-assessment.research.md (the product inventory)
- llp/0004-holy-grails.research.md (broad opportunities, for context)

Then the subject of the review:

- llp/0006-novel-ideas.research.md (the index of 24 proposals from four model families)
- every file matching llp/0006.0NN-*.md for NN from 000 through 023 (read all 24)

Task. The project owner asked: look over the novel ideas and decide which we should
(a) plan to incorporate now into the language or toolchain design,
(b) run some sort of experiment to determine whether they might lead to something exciting, valuable, and powerful,
(c) set aside for now unless something else makes them worth including, or
(d) discard after further thought.
The owner also asked whether we should make changes to the spec or design of the language to enable anything special.

Judge against the four goals (agent native; a very high performance ceiling; fast compilation and short development loops; replacing Rust and TypeScript in exact2 and snapback4) and against cost: semantic machinery added to the language, implementation cost before a compiler exists, the risk that the idea is cheaper as an ordinary library or tool feature, and dependence on components that do not exist yet. Be skeptical of ideas that sound powerful but whose payoff is unmeasured. Be willing to say an idea is a repackaging of something the drafts already imply, or of ordinary engineering. Also be willing to say an idea is undervalued by its own document.

Output, in Markdown:

1. A table with one row per sub-LLP, 0006.000 through 0006.023: number, short name, verdict (A, B, C, or D), confidence from 0 to 1, and one sentence of reasoning.
2. For each A: what concretely changes in which spec or design section, and why it must live in the language or toolchain core rather than in a library or a later addition.
3. For each B: the smallest experiment that could falsify it, what is measured, and the kill criterion. Say which experiments can run before a compiler exists (on paper, against the incumbent Rust and TypeScript codebases, or with a throwaway interpreter) and which need Pilot or a compiled target.
4. For each D: why it should be dropped rather than parked.
5. Merges and conflicts: proposals that are the same idea and should be folded together, and proposals that conflict with each other or with the current drafts.
6. Spec and design changes: changes to the language or toolchain design that would enable something special, whether or not tied to one proposal. Include any load-bearing assumption in the current drafts that these proposals expose as wrong. At most ten, most important first.
7. A ranked top five of proposals by expected value toward the stated goals, with one sentence each on why.

Write plainly. Do not pad. Do not invent facts about the products beyond what the documents say; mark your own inferences as inferences.
```

## Pass 1 input files

```text
edb9cb731cb77dd9b5f869f8767b5b9ad346058a9082eac256aed9ff487a00e5  2026-10-20T14:10:13  rules/RULES.md
c10c4a6c13823457f21a2d011f0950c9e4af22946bc4d6b7353990f17f9042b4  2026-10-20T13:50:54  rules/NOT-DOING.md
eeb9c210bfe77d7a520a69006bb84c8ceafe2f734fc9b3c2b91ac90bbd45d96e  2026-10-20T15:28:04  llp/0000.000-fire-goals.principles.md
76c9d4f6b12e3a0eb85c1511e9dcdd89e3e11f7107cafe057ab407d5fc359cdd  2026-10-20T15:38:10  llp/0001-fire-language-design.rfc.md
40c11523397c8bb19d209c9fd7cd9725589cc6cf8ea09f21dc9f9dd4e2bae28a  2026-10-20T15:34:33  llp/0001.002-fire-language.spec.md
06e8ffcba5606db98b12d5d54a757d6c1e572b3ab954d63ad3b59d0cca96126d  2026-10-20T15:33:16  llp/0001.003-fire-toolchain.spec.md
8c51cda8dd60857e1d4bb71ed44b7f656ca7aee58ab2f13cda1329e09ad9976d  2026-10-20T15:38:10  llp/0001.004-fire-targets-interop-and-migration.spec.md
92ba03badbfa00a384e4a42f9874545f2abc0c759d17477781d21f22698b896f  2026-10-20T15:33:49  llp/0005-two-product-inventory-and-plan-assessment.research.md
1c2d1b7c27ccfdc19801869c8ac892b8525876264fb6a23fd8c06c4611a13e06  2026-10-20T13:51:58  llp/0004-holy-grails.research.md
eb47594debae573b37dd77bdba9d29cd79f918875c407194ac515cb9a2e4fefd  2026-10-20T16:16:25  llp/0006-novel-ideas.research.md
5e57cf3c2f2a7ae1bc6820ff076f09919e7c86ffa6454e69ca8cee163d8083f1  2026-10-20T15:42:08  llp/0006.000-state-dependent-facts.rfc.md
51e30f5497251f81e96417c1ff6e94ad9043b724fe0890c8ae965e2f0ccfd34a  2026-10-20T15:42:08  llp/0006.001-automatic-incremental-computation.rfc.md
c72c33397ddcb53e19d02a49e3c4a0c0dda9786373883a6299e9460439e9ed01  2026-10-20T16:02:32  llp/0006.002-typed-implementation-tasks.rfc.md
568d818b7bf40806ea911eb2c8cdb6b4755c4d2b1f7ea325a0f245ecb8c839a0  2026-10-20T15:59:09  llp/0006.003-behavioral-change-contracts.rfc.md
c29941e01cdd02a578ef54608b76e23b0fd662256bfcb777df8e3d7a4a9ae787  2026-10-20T15:59:09  llp/0006.004-edit-aware-optimization.rfc.md
856be0129f4210902a1142127a10e3f09997edd012ba73aabd8a62f603b2beb5  2026-10-20T15:59:09  llp/0006.005-data-representation-search.rfc.md
3d13663c6cdc3068cb7b9218a1bb239e34fb13b537710ced521ab0d9e41c5547  2026-10-20T15:47:38  llp/0006.006-planned-remote-effects.rfc.md
d98e7cde2d8ba3c4f1e8c5af226bc7629c7c837b435ec28819a36840c69c7b24  2026-10-20T15:54:29  llp/0006.007-effect-derived-adversarial-schedules.rfc.md
06ddafed789ecc82f72659d71857c4e16ac290da310d1b57283a7314b4992d57  2026-10-20T15:55:05  llp/0006.008-trace-provenance-queries.rfc.md
233af89bd98e391cf8d622a536fb07eff080592584123fd559d84553fa7a3f3c  2026-10-20T15:55:43  llp/0006.009-spec-strength-and-unobserved-surface.rfc.md
f932515aafad44267aa0bec871015dc642fb2abb056be1c5a73f24595e06bb36  2026-10-20T16:00:34  llp/0006.010-shadow-oracles-and-the-evidence-ledger.rfc.md
1d7d4cb7e1cdca0728ed3073b473efefff5e24d8c7719434520a73ae6aaa6f18  2026-10-20T16:02:27  llp/0006.011-derived-authority-manifests.rfc.md
57d4095906af398c0377ff2ea8a82c934719f9359c06363d056bc7759026dd77  2026-10-20T16:02:24  llp/0006.012-frozen-heap-snapshots.rfc.md
95f6a2dba78f73d6669f1cb163193b82515e4f05c5b54e84e4ed808f437c67bd  2026-10-20T15:57:24  llp/0006.013-evaluation-budgets-as-a-portable-contract.rfc.md
ffecd06876bc527cbd21041fcc400dd64813b2e6ad241b3a03bcce9f67c70732  2026-10-20T15:58:02  llp/0006.014-regenerate-dont-maintain.rfc.md
f48cdc7047dad13ccc818e23ba36cd7bbd898e3c30560967acf13e9e15ff64c2  2026-10-20T16:02:21  llp/0006.015-latent-wins-in-the-existing-design.research.md
77ee71bdf9f81228c3945f41381ca279c0b44a2635ae82e8cb9593c2b665bb0d  2026-10-20T16:07:39  llp/0006.016-crash-and-partition-schedules.rfc.md
1b287500e05df2d19fd232d5c20b1d4783259b76e69b61cd12b0eead7630fb17  2026-10-20T16:08:22  llp/0006.017-solved-storage.rfc.md
cf013d7ff01e9f4f1e38ab8819749b66c582c5b298b095abcd873f346c158dee  2026-10-20T16:09:06  llp/0006.018-production-replay-capsules.rfc.md
895e18acedb9d756f2f3064c705944e89bb60322ed76d8997816eb18afd93472  2026-10-20T16:11:48  llp/0006.019-spec-addressed-body-store.rfc.md
a54d6430e387ff1ff172c8d203f24d449ebdf0f8b41a1eb78f32248f8c049156  2026-10-20T16:15:53  llp/0006.020-cross-target-lockstep.rfc.md
6f4eca03f29d07bc987c3c415eeea5918cd49e1171e014b4031e2f6e78d70372  2026-10-20T16:15:53  llp/0006.021-effect-transcripts.rfc.md
094858ea21d3ba267152ad8099be625df4146ea4e2569ce5d09918f2760bedcf  2026-10-20T16:15:53  llp/0006.022-disjoint-cone-integration.rfc.md
9a7882312f8f87538e2b440acb379a18c40fca895bc40f4a54157a19c4bf2786  2026-10-20T16:15:53  llp/0006.023-derived-cost-shapes.rfc.md
```
