# LLP 0001 directional review — Claude

**Reviewer family:** Claude
**Provider / runtime:** Claude CLI; claude-fable-5-1; xhigh
**Date:** 2026-10-20
**Redacted:** no
**Method:** cli-runner

[observed] Two actual blind reviews from this family are preserved below,
without rewriting their conclusions. The orchestration session authored the
revision and is not counted as an independent reviewer. The supplied briefs
asked about fundamental direction, not code or line-level editing. Each pass
used the same prompt for all seats; no seat saw another's response. Consumer
source code was not supplied. Reviews are advisory and do not accept the LLP.

Command configuration: `claude -p --model claude-fable-5-1 --effort xhigh`. Prompts were passed as input by the local
runner. The exact shared inputs are preserved in the
[GPT artifact](0001-fire-language-design.gpt.md#pass-1-review-input).
A review evaluates its input snapshot, not every subsequent working-tree edit.

## 2026-10-20 — pass 1

**Input SHA-256:** `fde9136aab9636ea75f8124693eb558796179e7f4c21dfc9fb662d9ca21fe355`
**Runner exit:** 0
**Elapsed seconds:** 219.0
**Input:** [pass 1 snapshot](0001-fire-language-design.gpt.md#pass-1-review-input)

[observed] Unabridged reviewer response follows.

---

**Verdict.** The revision is coherent at the goal level and removes the historical overclaims about erasure, zero runtime, free boundaries, and proof as whole-program correctness. It is not yet coherent at the memory model, and that is the hinge for replacing TypeScript. Five issues, most serious first.

**1. The memory and runtime split is unresolved, and the common subset hides it.**
- Issue: The revision defines one ownership model for systems code and then lets JS emit use host GC. The named workloads, retained graphs with callbacks, live subscriptions, and offline replay, are app-style shared-mutable-graph code. The local-first replica must run on both browser and native, so it lands in the common subset, which under the revision is the no-GC ownership regime. That is exactly the code the historical design kept in TypeScript because ownership discipline hurts there. Cancellation and drop sharpen the split: deterministic destruction needs ownership tracking on every target, while host-GC data cannot have deterministic drop. So either ownership is universal and app code pays Rust's tax on a GC'd host, or JS emit is a second dialect and "one language" means a thin portable core.
- Why fundamental: This decides whether app code is writable in Fire at all. A managed heap cannot be retrofitted later without splitting the ecosystem.
- Alternative: Put a managed reference type in the core semantics now. Implement it with host GC on JS, Wasm GC where available, and reference counting or a small collector on native. Resources stay owned with deterministic drop. Data may be managed. No-GC becomes a checked profile for systems modules, the same shape as the Tiger profile. The phrase "no mandatory tracing GC" already permits this. Make it a stated decision, not a hedge. The falsifier is the replica module written both ways.

**2. No control arm, and the training-data risk vanished from the plan.**
- Issue: The historical plan had a strict Rust profile phase to measure which properties change agent success before building a language. The revision measures baselines but has no control. Agent-cost acceptance cannot attribute gains to Fire rather than to a fresh, smaller codebase. The historical text names zero training data as the main risk. The revision is silent on it, yet it will dominate agent cost for years and confounds the measurement the other way. Replacing both incumbents also forces a choice the historical text dodged. Surface syntax can transfer Rust priors or TypeScript priors, not both.
- Why fundamental: The sequencing is build then measure. Without a control and a training-data mitigation, no milestone can falsify "build a language" against "fix the incumbents' tooling."
- Alternative: Run each workload milestone twice, once in Fire and once in the incumbent with the cheapest toolchain upgrade, meaning a strict profile plus structured diagnostics. Fire must win by a stated margin. Choose the syntax prior deliberately after the inventory shows which tier's code volume dominates. Carry a corpus plan with translators and a spec that fits in context.

**3. Sequencing proves the believed claim before the contested one.**
- Issue: Milestone three is the parser, codec, and native seam, which is the already-argued Rust-replacement path. The unproven claim is that Fire replaces TypeScript for app logic. That is tested only at milestone four.
- Why fundamental: If the app-side slice fails, the direction reverts to the historical two-tier design and systems work is re-scoped. Proving the known part first delays the decision that could redirect everything.
- Alternative: After the executable core, make the first product slice the browser/native replica module or the UI callback and retained-graph module. Run it on the interpreter and differentially test it against the live TypeScript version. Acceptance includes no escape hatches and agent cost comparable to TypeScript. The parser and codec seam comes second.

**4. "Replace Rust" is undefined for a dependency-heavy UI runtime.**
- Issue: Rendering, text shaping, windowing, and GPU access live in large Rust crates. A narrow C ABI cannot wrap those surfaces. Either Fire reimplements them or Rust stays as a thick layer. In the second case, most Fire-authored code in the UI product is graph logic, callbacks, and glue, not kernels.
- Why fundamental: It decides the design weighting. If Fire code is mostly logic and glue, app ergonomics and the managed-heap decision in issue one matter more than layout control and no-allocation profiles.
- Alternative: The inventory milestone classifies every Rust module as rewrite, keep behind a seam, or platform binding, with line counts. Vertical-slice acceptance counts wrapper code and boundary cost as Fire cost.

**5. Static checks before execution contradict the decoupling idea and the "demonstrate before adopt" rule.**
- Issue: The revision requires types, ownership, and effects to pass before Pilot runs checked programs. The historical design's key move was that code runs immediately while checking runs alongside. The revision also says reference-escape and Send rules must be demonstrated before adoption, but rules cannot be demonstrated on programs until a checker for them exists.
- Why fundamental: It puts the hardest component on the critical path to the first slice and prevents empirical design of the ownership rules.
- Alternative: The interpreter enforces ownership and capabilities dynamically, like a runtime borrow tracker, so programs run and are differentially tested first. The static checker is then validated by accepting the programs that ran correctly. Its rejections become evidence about the rules.

**Answers.** Coherent: yes at the goals, no at the memory model until issue one is decided. A common source language with target restrictions is sufficient only if the core has a managed reference type. Otherwise it hides a dialect split that aligns exactly with the target split. Cheapest falsifying first slice: the portable replica module on a dynamically checked interpreter, measured against the TypeScript incumbent with a control arm.

**Chosen direction.** One language whose core has owned resources plus managed data references, with no-GC and Tiger as checked profiles. Interpreter with dynamic enforcement first. App-side portable slice first. One compiled backend chosen after that slice, likely C emit for native and Wasm together, with JS emit treated as a separate falsifiable bet.

Confidence: 0.6 that the amended direction replaces both incumbents for the stated products. 0.3 for the revision as written.

---

## 2026-10-20 — pass 2

**Input SHA-256:** `37da2ac43f5563f312cc30b83f2a62e51d0dc533713c8a32099d81676c5c0dfd`
**Runner exit:** 0
**Elapsed seconds:** 167.8
**Input:** [pass 2 snapshot](0001-fire-language-design.gpt.md#pass-2-review-input)

[observed] Unabridged reviewer response follows.

---

**Direction and confidence**

The amended direction is coherent in outline: one safety and aliasing model, explicit per-type reclamation policies, explicit transitions, owned plus managed tested first. It is not yet coherent in detail. Section 3.6 contradicts its own central claim, and Part 8 as written measures authoring cost but cannot falsify the memory-policy approach.

Confidence that the direction is right: moderate.
Confidence that Part 8 as written can falsify it: low.
Both rise to high if the five items below become stated experimental assumptions. None requires a human decision now.

**Fundamental issues**

1. **The policy table mixes what values mean with how storage is reclaimed.** Section 3.6 says reclamation choice does not change value meaning or reference validity. The same table then lists exclusive mutation, identity, isolation, and cycles as policy contracts. Those are aliasing semantics, not reclamation.
   - Why fundamental: if policy carries aliasing semantics, four policies are four value models, and a module default silently changes program meaning. The entire "one model, several policies" claim depends on this separation.
   - Alternative: define two axes. Sharing discipline lives in the type on every target: unique mutable, shared frozen, or shared mutable through an explicit cell. Reclamation is a separate attribute on the declared type or region, and only that attribute may take module defaults. State which combinations are legal and test only those.

2. **Cycle and retention behavior for managed data is undefined exactly where the first slice lives.** Retained state, callbacks, and subscriptions form reference cycles by construction. Native refcounting leaks a cycle unless broken; host GC reclaims it. The phrase "where portable" lets the two targets disagree on this.
   - Why fundamental: the logical lifetime of a cycle is infinite under one strategy and finite under the other. A slice developed on JS can depend on behavior native cannot provide, and the comparison cannot distinguish a model failure from a target difference.
   - Alternative: fix the portable contract as an experimental assumption. Recommended arm: cycles are not guaranteed reclaimed, retained state must break them with a weak or owned edge, and Pilot reports reachable subscriber objects at unsubscribe as a failure. The competing arm is a mandatory native cycle collector with matching semantics. Either is testable in the slice. Leaving it open is not.

3. **It is unclear whether policy belongs to the declared type or to the compiling module.** "Types and regions express the contract" means nominal per type. "Modules may select defaults" could mean per-use policy polymorphism. A record returned from an arena-default module into a managed-default module has no stated policy.
   - Why fundamental: this is the hinge that turns policy combinations into separate languages. Policy-polymorphic signatures add a second generic dimension that every library must abstract over or fork.
   - Alternative: policy is nominal on the declared type or on the region binding that holds the value. A module default only fills an omitted annotation at a declaration site. Checked restrictions filter which types may appear; they never retype. Crossing a module or target boundary never changes policy. Only an explicit transition expression does.

4. **The first comparison has no stated hypothesis, so it cannot pick a default or reject the approach.** An arena cannot hold subscription callbacks that outlive every request or frame. So the "arena alternative on the same workload" covers decode scratch only, and "select the default from that comparison" decides nothing about retained data. No retention oracle is shared across the Fire, Rust, and TS arms.
   - Why fundamental: the memory-policy claim is that explicit policies catch lifetime and retention errors at acceptable authoring cost. Without a falsifier and an oracle applied to every arm, the experiment measures tokens and little else.
   - Alternative: reframe M0 and M1 as a transition experiment. Enumerate the transitions the slice needs: arena decode promoted into managed retained state, a managed borrow inside a callback, an owned handle released on unsubscribe, and cancellation during suspension. Each must map to one of the four allowed compositions. Define one oracle for all arms: at unsubscribe with a completion still pending, no subscriber reference is reachable and every handle is closed, verified by instrumentation in each arm. Falsifiers: a required transition outside the allowed list, a correct program the checker rejects without an escape, or Fire ceremony on a routine change exceeding the TS diff by a factor fixed before the run.

5. **The most permissive target validates first.** M2 emits JS before any native run. Host GC keeps every stale borrow alive, so JS cannot reject programs the lifetime rules forbid. Differential tests against JS behavior pass where native would fail.
   - Why fundamental: one observable semantics is the stated goal, but the method cannot observe divergence until M3. Code written against M2 drifts toward JS-only assumptions.
   - Alternative: Pilot with strict dynamic enforcement is the conformance oracle on every target. JS emit either carries those checks in a checked build or is statically rejected; agreement with host GC is not evidence. If a native backend is far off, run the retention and cancellation fixtures through a minimal C lowering of the Pilot subset alongside M2.

**Answers to the two questions**

Is the first comparison bounded and capable of falsifying the approach? Bounded, yes. The slice is small and its fixtures are enumerable. Capable of falsifying, only partly. It can reject the Pilot rules and expose ceremony. It cannot show cross-target agreement before M3, cannot choose a default because arena and managed do not compete on the same data, and cannot show a memory benefit over TS without a shared retention oracle. The alternatives in items 4 and 5 supply the missing pieces.

Minimum common contract that keeps policy combinations one language:

- **Sharing discipline is in the type** and identical on every target. Reclamation is a separate attribute and is the only thing a default may set.
- **Policy is nominal.** A value has one policy from declaration to release. Module defaults fill omitted annotations; restrictions filter types; neither retypes across a boundary.
- **Every transition is an explicit expression** with allocation and failure visible: copy, promote, borrow-scope, handle release. No implicit coercion between policies.
- **One borrow rule for all policies.** A borrow cannot escape its owner or region, cross a suspension, or survive a reentrant callback.
- **Required cleanup is scoped or explicit** under every policy. Finalizers are never load-bearing.
- **Identity and equality are defined once.** Structural for frozen values; reference identity only for shared-mutable and handle types.
- **Cycle behavior is defined once** in the portable profile, per item 2.

Everything below that line may vary by target and be measured: collector versus refcount, arena implementation, Wasm linear versus GC memory, and physical reclamation latency.

---

## Disposition

[inferred] Revise and remain Draft. The integrated treatment of agreements,
single-seat hypotheses and unresolved choices is in
[LLP 0003](../0003-prior-art-lessons.research.md#panel-findings--2026-10-20).
The final working text incorporates second-pass advice and has not received a
third panel pass. No claim of reviewer acceptance is made.


## 2026-10-20 — integrated plan after novel-idea triage

**Reviewer family / runtime:** Claude / Claude CLI
**Requested model / effort:** claude-fable-5-1 / xhigh
**Date:** 2026-10-20 (America/Los_Angeles; run completed 2026-10-21 UTC)
**Redacted:** no
**Method:** cli-runner; one blind directional pass
**Runner exit:** 0
**Input manifest SHA-256:** `c5cf69cdbbd505deb0d957a32ab8e1f37e8f19c205800304e1050ab90b3511b5`
**Raw response SHA-256:** `f3954d94fd3ef78ca25d31a0465abe11cca5ebddc24c3052c294e2bfc13a01cc`

[observed] Actual response below, unabridged, including any emitted progress
text. The same frozen working-tree snapshot and prompt went to all seats;
previous reviews and other seats' responses were not supplied. Later concurrent
workload/reload drafts were not in this input. Relative links in the raw
response retain the reviewer's snapshot-relative form. The shared prompt and
input hashes are in the [integrated assessment](0001-fire-integrated-plan.codex.md#review-input).
The primary reviewer evaluated these claims rather than treating every proposed
remedy as accepted. This review does not ratify an LLP.

---

I've read the goals, the main RFC, all four children, the triage decision and its result tally, the novel-ideas index, the two-product assessment, the schema and tuned-variant RFCs, the Lean RFC, both product research docs, the incorporated child RFCs with their experiment results, and the Expose README and Cargo workspace. Findings follow, most serious first. Experiment results cited from LLP 0006.x ran on Rust or TypeScript incumbents and models, not on Fire. Every diagnostic code and budget named below is proposed text, not implementation evidence.

## Findings

**1. The profile partition and the thread deferral leave the decisive native workloads with no legal home.**

- Evidence: LLP 0001.002 §1 and §14 make the systems profile forbid `object`, `frozen`, managed storage, and `async`. §8.4 marks managed storage portable-only. §11.1 builds the thread model on frozen data being shareable. LLP 0001.004 §1.2 lists threads absent on every target and `block` as systems-only. LLP 0001.004 §7.3 translates immutable `Arc<T>` to frozen, and LLP 0005 §2 names Arc-shared immutable images and the graphics stack as the Rust actually in use. The parent RFC Part 4 asks only for no mandatory tracing GC or large runtime in the systems profile, which refcounted frozen data does not violate.
- Why fundamental: Expose's shell, per its README and workspace, is a retained scene graph with listeners, evdev input, DRM page flips, and sys crates in one program. It needs objects and async on one side and blocking I/O, layout, FFI, and threads on the other. Neither profile admits that program, and §1 forbids systems code from calling portable callees, so the architecture is forced into a shape the products do not have. The same holds for exact2's host crates and the snapback4 server.
- Status: a demonstrated contradiction between §11.1 and §1/§14, plus a parent/child mismatch. Thread deferral is acknowledged, but the partition that would make threads unusable in systems code is not. The parent RFC also still places native at M3 while LLP 0001.004 §2 and LLP 0005 §4 place a C lowering at M2.
- Change: make profiles additive restrictions on one language. Systems adds layout, raw pointers, intrinsics, and extern without an adapter. Bounded adds no-alloc and no-recursion. Neither removes frozen, object, or async. Specify thread confinement for objects, move for values, atomic refcount for frozen, and typed channels before M2 freezes lifetime rules. Add a second M0 slice: a native frame loop with a blocking vsync wait, input on a second thread, and a retained scene with listeners, compared against the Expose Rust slice.

**2. The human-review constraint has no implementation path yet.**

- Evidence: LLP 0000.000 §1 says humans review tests, contracts, manifests, and audits and never Fire. LLP 0001.002 §12 puts tests in Fire source beside the code. The review surface is design change eight in LLP 0006.024 and waits for the M1 slice. The LLP 0006.014 result found that signatures plus existing tests did not determine the body, and defaults, numeric formatting, and error text escaped. LLP 0001 §8.3 and §8.4 count human review and human help in the agent-loop measure.
- Why fundamental: the constraint is coherent only if what humans review is not Fire syntax and is sufficient to catch the escaped-defect classes. Today tests are Fire syntax and the surface that would show behavior is unspecified. M1 will therefore either have humans reading Fire, silently reversing the constraint, or no human review, which empties the measure. I assess the constraint as viable, but only with a behavioral review surface specified first.
- Status: the tests-are-source conflict is demonstrated. Whether a behavioral surface closes the gap is a hypothesis.
- Change: specify the review surface before M1 as a projection of facts the toolchain already computes: signature, effect, storage, authority, and schema diffs plus transcript or witness diffs of affected tests. Decide the test-format question explicitly: either tests have a data form humans read, such as fixture files, operation scripts, or transcripts per LLP 0006.021, or state that humans read the test subset of Fire. Make the surface an M1 deliverable used in the agent-loop comparison.

**3. Two spec rules cap the performance ceiling for the Rust-shaped majority.**

- Evidence: LLP 0001.002 §4.3 and §8.3 forbid views as fields, and §8.5 forbids views inside region records. §8.4 makes `@r` the single lifetime variable. LLP 0001.000 D.2 says a zero-copy decoder must tie its result to its input and returns owned values until ownership rules allow it. §6 obliges the compiler to remove every provable trap, while LLP 0001.003 §4.2 lets release remove a check only when a recorded proof artifact covers the site. LLP 0006.024 design change twelve flags §6 as unbounded but leaves it. §4.1 claims `i53` and `size` pay nothing on any target.
- Why fundamental: the Rust being replaced is parsers, codecs, lexers, and renderers whose hot paths are borrows into input buffers and index loops. Under the draft, safe Fire must copy input into a region, and checks either stay under §4.2 or vanish under an unbounded §6 obligation. The ceiling then exists only through raw pointers in unsafe blocks. Native `i53` arithmetic also needs an explicit range compare rather than an overflow flag, so the pays-nothing claim is unsupported off JavaScript.
- Status: the §6 against §4.2 conflict and the region-view rule are demonstrated. The throughput lost is a hypothesis, and the lexer probe is the right place to measure it.
- Change: extend the existing lifetime variable to views, so a view marked `@r` is valid for region r and may be stored in region records when its referent lives in r or in an enclosing region named by parameter. That is one rule, not a lifetime system. State that compiler-internal range and bounds elision is a semantics-preserving optimization permitted in every mode, with named analyses, effort limits, and the residue report, and reserve proof-artifact gating for contracts and unchecked intrinsics.

**4. The integration multiplies per-change work without a bound, and holes block migration builds.**

- Evidence: LLP 0001.002 §12 runs the previous body and trivial bodies on every body change. LLP 0001.003 §3.4 runs random schedules for as long as the test budget allows and runs lockstep on every claimed target inside the test budget, which puts a native build in the loop. LLP 0001.004 §7.2 step three runs incumbent fixtures on every change. §4.1 calls closure-keyed test caching the largest saving. §2.5 and LLP 0001.002 §3.3 forbid a build or test pass for a package with a hole, while the translator emits a hole for every unmapped construct.
- Why fundamental: the sum of per-change work is unbounded by the spec, and the only mitigation rests on test locality in corpora nobody has measured. Integration-style tests in Expose and exact2 reach most of a package. Holes mean a translated crate cannot build or shadow-test until it is fully mapped, which defeats one-seam-at-a-time inside a module.
- Status: the holes, build refusal, and shadow protocol interaction is demonstrated. Schedule sampling filling the budget is by construction. Test locality and interpreter speed are hypotheses.
- Change: specify two tiers now. Blocking: check plus Pilot tests of the changed closure. Asynchronous and attributed to the commit: lockstep, trivial bodies, schedules, shadow, and the full authority audit. Fix random schedules at a small per-change sample. Let a hole compile to a labelled trap so incomplete packages build and shadow-test under an incomplete claim, reserving refusal for release and completion claims.

**5. Written-back annotations become claims, which recreates the repair ripple the design exists to remove.**

- Evidence: LLP 0001.002 §3.1 lets the tool write inferred rows back and treats an agent-written row as a checked claim, with no textual marker distinguishing the two. §9 makes a `pub` row smaller than its body an error. §9.2 infers `uses` clauses and writes them back up to the nearest `provide`. §3 and LLP 0001 §5.3 rely on signatures being a complete interface so callers never need the body.
- Why fundamental: after the first write-back every inferred row looks like a claim. The next widening deep in a call tree yields an error turn instead of a rewrite, and it ripples up every public caller one turn at a time. The same ripple turns body edits into interface edits and weakens the interface-hash caching premise.
- Status: demonstrated from the text. The magnitude is a hypothesis.
- Change: mark tool-owned annotations distinctly from claims so the formatter may rewrite them freely while claims stay checked. Let the formatter propagate inferred public rows within a package rebuilt together, and report widening as a review-surface row rather than an error. Measure interface churn by replaying the probe modules' git history against candidate signatures.

## Direction

Keep the destination and the core model, but do not freeze M0 or M1 acceptance until five amendments land: profiles become additive and a native frame-loop slice joins M0; the review surface and test format are specified; the view-in-region rule and elision policy are settled; per-change work is tiered and holes can build; tool-owned annotations are marked. For Expose specifically, Swift and Objective-C reach Fire through the existing C-export path, so that is not a blocker, but the thread and profile gap is. Confidence that the plan with these changes reaches a credible M3: 0.6. I do not accept the plan on the user's behalf.

Strengths to preserve:

- Second-class borrows with one lifetime variable, three sharing forms identical on every target, and resources with owners independent of any collector.
- Capabilities as values with derived use checked against an approved grant, and foreign trust mirrored into the manifest.
- Pilot as reference semantics, lockstep with a shrunk witness, closure-keyed test caching, and shadow testing on the products' own fixtures.
- The kill discipline: three proposals withdrawn on pre-registered criteria, and spec text tightened after the spec-strength result.
- Design choices traced to production defects, such as `i53`, scalar-order strings, one spelling per construct, and stable item identities.

Two smallest decisive experiments:

1. Paper classification, no compiler needed: classify every module in Expose's product crates, exact2's Linux host, and the snapback4 server by which profile features it needs. Count modules that need both halves of the partition. A large fraction falsifies the partition.
2. Blind review-surface test using the LLP 0006.014 artifacts: give a second-family reviewer only the proposed surface for the regenerated meter and codec bodies and ask for accept or reject. If the escaped defaults and formatting defects are not caught, the human-review constraint needs revising before M1.
