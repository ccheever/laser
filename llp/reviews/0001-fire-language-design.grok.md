# LLP 0001 directional review — Grok

**Reviewer family:** Grok
**Provider / runtime:** Grok CLI; grok-4.7; xhigh
**Date:** 2026-10-20
**Redacted:** no
**Method:** cli-runner

[observed] Two actual blind reviews from this family are preserved below,
without rewriting their conclusions. The orchestration session authored the
revision and is not counted as an independent reviewer. The supplied briefs
asked about fundamental direction, not code or line-level editing. Each pass
used the same prompt for all seats; no seat saw another's response. Consumer
source code was not supplied. Reviews are advisory and do not accept the LLP.

Command configuration: `grok -p <prompt> -m grok-4.7 --effort xhigh`. Prompts were passed as input by the local
runner. The exact shared inputs are preserved in the
[GPT artifact](0001-fire-language-design.gpt.md#pass-1-review-input).
A review evaluates its input snapshot, not every subsequent working-tree edit.

## 2026-10-20 — pass 1

**Input SHA-256:** `fde9136aab9636ea75f8124693eb558796179e7f4c21dfc9fb662d9ca21fe355`
**Runner exit:** 0
**Elapsed seconds:** 181.0
**Input:** [pass 1 snapshot](0001-fire-language-design.gpt.md#pass-1-review-input)

[observed] Unabridged reviewer response follows.

---

One source language can replace Rust and TypeScript for these products. The revision is a coherent destination only if the default semantics are the shared application behavior, with a systems profile on top. It is not yet coherent as one ownership model plus a small cross-target subset.

Confidence: 0.71

### 1. The shared language is the hard part, and it is still unspecified

The revision allows host GC on JavaScript and no mandatory tracing GC on native and Wasm, while deferring reference escape and shared-state rules. The code that must match on both targets is the bulk of the software: callbacks, retained graphs, subscriptions, cancellation, and JSON-shaped data. That is the language. A small conformance subset does not cover it.

Host GC can reclaim memory. It cannot define resource release, callback re-entry, or the lifetime of platform objects the program does not own. UI and live subscriptions are re-entrant and cyclic. Arena handles can represent that, but only if cycles, escape, and destruction are in the core semantics now. Drop timing has to be classified up front: memory reclamation may differ by target; resource shutdown, error, and effect order may not.

**Alternative:** Specify one observable model for values, errors, effects, resource shutdown, re-entrancy, and handle identity. Treat tracing GC as a JavaScript reclamation strategy only. Represent graphs and host objects as explicit handles on every target. Admit two implementation regimes under that model: an application regime and a systems regime.

### 2. An ownership-first default replaces Rust and misses TypeScript

Safe ownership, lexical borrows, caller-provided allocation environments, and no mutable aliasing make the common case pay the systems tax. Agents already spiral on lifetimes and async in Rust. Ordinary application code was the TypeScript tier because it did not need that apparatus. Historical training-data mitigation was “keep TypeScript” plus “look like Rust.” Neither survives a new default that behaves like neither incumbent.

Tiger-style bounds as an opt-in profile is the right shape. The default memory discipline is still the systems one.

**Alternative:** Make the default application regime: move and immutable sharing, mutable uniqueness without borrow annotations, regions or caller environments only where lifetime is bulk, and explicit resource destruction. Put lexical borrows, aliasing exclusion, and no-GC layout in an opt-in systems profile used by parsers, codecs, and tight runtime cores. Judge the default by whether an agent can write it with less ceremony than Rust and with a checker the TypeScript program lacked.

### 3. The proposed sequence can succeed while the thesis is false

Ownership examples and a parser or codec seam are the half Rust already covers. They can look good with no answer for host callbacks, retention, cancellation, or same-behavior JavaScript and native execution. An interpreter can bless a model that direct JavaScript cannot implement. One compiled backend is the right budget, and for this thesis the hostile backend is JavaScript plus host callbacks, not a native or C prototype.

**Alternative:** After the baseline inventory, define the semantic core as one real product module with structured data, a retained listener set, a host callback, failure, and cancellation. Run the same tests on the interpreter and on direct JavaScript emit. Add the systems profile on a real parser or codec only after that module has one memory story. Bring native execution in as conformance of those same programs. Require the later vertical slice to keep incumbent languages at platform and library edges only, so the slice cannot pass by leaving the hard product logic in Rust and TypeScript.

### 4. Product replay is not the language’s effect model

Deterministic simulation through capabilities is a testing tool. Offline replicas, durable mutations, and live subscriptions are product behavior: log order, convergence, and what a listener is guaranteed to see. The historical design folds simulation into the language. Left unstated, that pulls replica semantics into the scheduler and the effect system.

**Alternative:** Keep the language’s controlled replay single-threaded and test-only. Keep durability, sync, and subscription consistency in product libraries. Say explicitly that pure effects do not specify multi-replica execution.

### 5. The four goals still have no priority, so the old end state remains authorized

The revision retracts the permanent TypeScript tier, zero runtime, lossless TypeScript projection, function-grain caches, a stable Rust ABI, and proof-as-machine-correctness. The goals text still leaves a companion application tier open and sets no order among agent loop, performance ceiling, compile cost, and browser reach. Every milestone then inherits a full scorecard of latency, size, memory, and agent cost. An early backend will lose to Rust on performance and can kill a semantic experiment that should have been kept.

**Alternative:** Rewrite the fourth goal as “one Fire source for product code, with JavaScript and Wasm as required emits and TypeScript as a bridge.” Set a priority: shared observable semantics and agent-writable application code outrank the performance ceiling; the ceiling is the systems profile. Give each early milestone one falsifier. Hold the performance scorecard until the dual-target module exists.

---

## 2026-10-20 — pass 2

**Input SHA-256:** `37da2ac43f5563f312cc30b83f2a62e51d0dc533713c8a32099d81676c5c0dfd`
**Runner exit:** 0
**Elapsed seconds:** 169.2
**Input:** [pass 2 snapshot](0001-fire-language-design.gpt.md#pass-2-review-input)

[observed] Unabridged reviewer response follows.

---

The amended direction is sound if memory policy is a declared validity contract under one trace semantics. It is unsound while policy is treated as interchangeable reclamation, and while M0 is a default bake-off.

**Direction:** Keep one language. Make owned, region, managed, and later fixed storage explicit type or region contracts, composed only by a closed set of edges. Required cleanup stays independent of the recycler. Use the first slice as a two-arm trace test, and leave RC-versus-GC, weak references, and fixed storage as later experiments.

**Confidence:** Medium-high. Milestone order and the ban on finalizer-driven I/O are the right shape. Two framings still let policies and targets diverge while counting as one language.

### 1. Policy is framed as reclamation that leaves meaning and validity unchanged

**Issue.** §3.6 says choosing how storage is reclaimed need not change what values mean or whether references remain valid. The policies in that same section do change those facts: moves invalidate unique references, region reset invalidates a cohort, promotion defines identity, managed sharing keeps aliases alive, and fixed storage fails on exhaustion. Sockets, subscriptions, and cancel are tied to the same choice.

**Why fundamental.** The experiment’s oracle can move. A native, JS, or Wasm difference in identity, aliasing, or unsubscribe timing can be logged as cost, and the approach still passes. Composition then cannot fail.

**Alternative.** Fix three layers in the M0 trace spec. Resource operations (close, unsubscribe, cancel, release of an owned handle) occur at specified points on every target. The type or region rule defines validity, aliasing, identity, and exhaustion. Physical recycle timing is measured and invisible to the program. A difference in the first two layers is a semantic failure. Product-visible state and subscription ordering follow the incumbent; identity, release, and reentry follow this spec.

### 2. M0 picks a default, so it never tests composition

**Issue.** The steering question is different policies for different data in one program. §3.6 tests owned resources plus one shareable abstraction, adds an arena alternative, and selects the default. Part 8’s slice is one live subscription. A shareable encoding can match the incumbent alone. The arena arm can be discarded as “not the default” without a legal promotion, a rejected escape, or a shared trace vocabulary.

**Why fundamental.** A winning default leaves safe composition untested. A losing arena arm can be read as “several policies do not compose,” even though a later systems module still needs regions.

**Alternative.** One target-independent trace set: decode, retain, notify, reenter, cancel with I/O pending, unsubscribe. A shareable arm and a region/owned arm both emit those traces. The required edge is promotion of the inbound buffer into retained state, plus an owned handle for pending I/O. Advance only when the traces agree and the illegal edges fail. Choose a module default only after both arms are scored. Leave fixed storage out.

### 3. Portable managed data still contains two semantics

**Issue.** §3.6 puts reclamation strategy, cycles, weak references, and finalization observability in the managed contract and requires them to agree across targets. It also allows native reference counting or a collector, and JS host GC, to differ. §9.3 allows that difference only where unobservable. A callback that closes over subscription state is a cycle. Unsubscribe is the product-visible break. An observable cycle strategy makes JS and native different languages; an unobservable one is outside the portable contract.

**Why fundamental.** This is how M2 can succeed on JS and M3 can split the language on the same source.

**Alternative.** The portable sharing contract is stable identity while reachable, the declared mutation rule, and cycles remaining logically live until an explicit break such as unsubscribe. Required cleanup is that break. Collector choice, pause time, weak references, and finalizers stay non-portable and out of the slice. Host GC and reference counting qualify only by meeting that contract.

### 4. The slice can pass operationally without a checked common rule

**Issue.** M1 allows labelled dynamic enforcement. §3.6 says one execution is not a static guarantee, then lists subviews, container mutation, region reset, cycles, reentry, and cancellation. Part 8’s product slice is much smaller. Nothing requires a static rejection of an illegal cross-policy edge before JS emit becomes the reference.

**Why fundamental.** Dynamic traces can match TypeScript in a runtime that is still several policies behind a style guide. Taking the whole §3.6 matrix as M1 scope does the opposite: it builds a general lifetime checker before the slice has earned one. Either reading fails bounded falsification.

**Alternative.** Bound the matrix to this slice. Pilot traps three illegal programs on the shared traces: a managed value retaining a region pointer, a callback outliving its captures, and a borrow held across suspension or reentrant notification. Before M2, one static check rejects the region escape on the supported subset. Leave subviews, threads, and fixed storage unclaimed.

### Is the first comparison bounded and able to falsify the approach?

It is bounded if it stays one subscription: a fixed message, a retained update, a callback, unsubscribe or cancel with I/O pending, the incumbent, and one cheap tooling control. Fixed storage and a second Wasm runtime stay out.

It cannot yet falsify “policies compose into one semantics on native, JS, and Wasm.” It can falsify “this slice is ordinary Fire” and “arenas are a good default for retained state.” A single winning default can avoid composition, host GC can pass M2, and reclamation differences are allowed not to count. The four changes above are what make failure meaningful.

### Minimum common contract

Policy combinations stay one language only when all of the following are fixed once:

- Evaluation, errors, identity of live values, and async or cancel order are the same under every policy.
- Resource-release points are the same on every supported target and do not depend on the recycler.
- A policy is a validity, aliasing, and identity rule that appears on the public type or region. Module defaults and target flags may tighten checks. They do not reinterpret the rule.
- Cross-policy transfer is only a non-escaping borrow, an explicit promote or copy with visible allocation and a defined resulting identity, or an owned opaque handle. Each rejected edge is rejected on every target.
- A sharing abstraction has one mutation and thread rule everywhere it is offered. A target that cannot meet it does not offer it.
- Programs cannot observe collection, weak references, or finalizers.

A new policy that needs its own calling convention, cleanup timing, or async rule is a separate language and stops the experiment.

---

## Disposition

[inferred] Revise and remain Draft. The integrated treatment of agreements,
single-seat hypotheses and unresolved choices is in
[LLP 0003](../0003-prior-art-lessons.research.md#panel-findings--2026-10-20).
The final working text incorporates second-pass advice and has not received a
third panel pass. No claim of reviewer acceptance is made.


## 2026-10-20 — integrated plan after novel-idea triage

**Reviewer family / runtime:** Grok / Grok CLI
**Requested model / effort:** grok-4.7 / xhigh
**Date:** 2026-10-20 (America/Los_Angeles; run completed 2026-10-21 UTC)
**Redacted:** no
**Method:** cli-runner; one blind directional pass
**Runner exit:** 0
**Input manifest SHA-256:** `c5cf69cdbbd505deb0d957a32ab8e1f37e8f19c205800304e1050ab90b3511b5`
**Raw response SHA-256:** `4537928b72e457c08fd2f948e2652d79ae0e5c724b034f6593eacfb6e2ff19c3`

[observed] Actual response below, unabridged, including any emitted progress
text. The same frozen working-tree snapshot and prompt went to all seats;
previous reviews and other seats' responses were not supplied. Later concurrent
workload/reload drafts were not in this input. Relative links in the raw
response retain the reviewer's snapshot-relative form. The shared prompt and
input hashes are in the [integrated assessment](0001-fire-integrated-plan.codex.md#review-input).
The primary reviewer evaluated these claims rather than treating every proposed
remedy as accepted. This review does not ratify an LLP.

---

I'll review the frozen Fire plan as one directional reader: required LLPs first, then the schema, tuned-variant, Lean, and novel-idea docs those decisions depend on. No edits, no other reviewers' artifacts.The triage decision and the four goals set the bar. I'll read those next, then the design and the four child specs for contradictions the integration created.The triage folded five ideas into the drafts and then killed or narrowed several experiments. I'll read the amended specs against the product goals and the expose context.The plan should not be accepted as the build spec. Four contradictions landed with the novel-idea integration, and each one blocks a stated goal. The four draft defects already recorded in LLP 0006.024 (close-during-delivery, the dead `Scope` handle, transfer of values that contain object handles, and unbounded check elision) are not restated below. They still sit in the oracle the new machinery treats as a pass condition, so they have to be decided before that oracle is built.

## 1. At completion, humans are required to review tests that the plan has turned into Fire source

Goal 1 says humans review specifications, tests, contracts, manifests, and audit reports, and never Fire source (LLP 0000.000 §1). Goal 4 says success includes replacing the tests needed to ship both products (LLP 0001 §8.4), and the migration protocol then deletes the incumbent (LLP 0001.004 §7.2 step 5). Tests in the language spec are `test` blocks in `.fire` files (LLP 0001.002 §12). Contracts are `requires`/`ensures` on those same items. After the incumbent is gone, the artifacts humans are allowed to read no longer contain the behavior.

What the integration actually added does not fill that hole. The manifest carries grants, derived use, and trusted foreign rows (LLP 0001.003 §5.1). The evidence record carries status labels (LLP 0001.003 §4.4). The observable diff that would describe a change without Fire source is design change 8, and LLP 0006.024 defers it until the M1 slice. The regenerate experiment already showed why labels are not a substitute: a spec unit of signatures plus existing tests accepted a codec that missed 2,034 held-out comparisons and a meter whose row limit was 100,000 against the incumbent's 8,192, because no test pinned the defaults (LLP 0006.014, experiment result). LLP 0001.003 §4.4 still offers a `bounded` claim that §3.4 of the same document says the schedule experiment made unreachable. The vocabulary humans would read is already out of date.

This is a demonstrated contradiction between the two goals, sharpened by incorporation. Keep the agent-only rule. Treat product fixtures, LLP acceptance examples, and the witness projection (shortest differing prefix, the two records, the fake script) as the tests humans review. Keep Fire `test` blocks as agent implementation of those fixtures. Specify that projection as a `fire` command before any milestone whose acceptance is a human yes. Forbid `fire fmt` from writing `fire.grants`.

## 2. The systems profile rejects the sharing forms the migration emits, and the milestone table can pass without noticing

The systems profile forbids `object` and `frozen` declarations, managed storage, and `async`. Its stated users are codecs, parsers, interpreters, renderers, and device cores (LLP 0001.002 §1 and §14). The translator maps immutable `Arc<T>` to `frozen type` and `Rc<RefCell<T>>` / `Arc<Mutex<T>>` to `object type` (LLP 0001.004 §7.3). The unratified shim maps the same `Arc<T>` to a `resource` with `clone` and `close` (LLP 0001.005 §D.3). One Rust pattern, three types, and the profile aimed at that code rejects two of them.

That is the bulk of the work. LLP 0005 counts about 770k lines of first-party Rust against about 34k of TypeScript, and about 300k lines of rendering and host code whose ordinary sharing is `Arc` of immutable images. Expose's frozen product slice is the same shape, and it is not a browser app: `product/scene`, `product/input`, `product/input-evdev`, `product/backend-drm`, `product/backend-drm-linux`, and `product/backend-drm-linux-sys` (expose/Cargo.toml), with a native system UI and Linux/DRM/input as the host (expose/README.md). Swift and Objective-C stay retained shells. The decisive Fire workload is one program that keeps a scene graph, builds a per-frame buffer, and calls DRM and evdev through `extern`. Portable code may call systems code, but a systems module cannot declare the frozen image or the scene object, and a portable module does not get layout, SIMD, or `unsafe`. A legal split is a display list of values at the boundary. The specs never say that, and the translator will not emit it.

The parent milestones still allow this to stay invisible. M0 is the subscription slice, M2 is JavaScript emit, and native is M3 (LLP 0001 §8.2). LLP 0001.004 §2 puts C lowering beside JavaScript at M2, and §7.3 makes the `key.rs` / `lexer.rs` / `meter.rs` translation report an M0 deliverable. An implementer who follows the parent RFC can pass M0 and M2 on the TypeScript client while the host slice does not typecheck. Frame-time cost of the display-list copy is a hypothesis. The illegal `Arc` translation is not.

Change: one composition rule that can type a scene update calling a systems `present` of a shared immutable buffer, and one `Arc` mapping used by both the translator and the shim. Run that rule on a small expose-shaped program in M0, next to the subscription slice.

## 3. Cross-target lockstep compares lowerings of one IR, then treats agreement as conformance

LLP 0001.003's summary says one intermediate representation means a check, a Pilot run, a test, and a compiled artifact can never disagree about what the source means. LLP 0001.004 §2 compiles native and Wasm by lowering that same Pilot IR. JavaScript is another emitter of it. Lockstep runs one fake script through those emitters and compares projections (LLP 0001.004 §1, LLP 0001.003 §3.4). LLP 0001 §9.6 already says that sharing IR or source does not establish semantic equivalence. LLP 0001.004 §1 says a shared frontend or IR bug makes every backend agree incorrectly, and offers an "independent language fixture corpus" as the remedy. A corpus executed by the same IR is not a second semantics. LLP 0006.024 design change 1 said to soften the "can never disagree" sentence when lockstep was incorporated. The sentence is still the summary of the toolchain spec.

The historical failure this goal exists to prevent is two runners drifting on integers, string order, and untaken branches (LLP 0006.020, citing snapback4). Lockstep will catch emitter bugs. It will also certify a wrong IR. The independent check already sketched in the plan is LLP 0002 §A.1: a small executable model written from the stated semantics, not copied from the interpreter, covering the slice's values, notifications, cancellation, and resource events. It is off the milestone path. Product shadow (LLP 0001.004 §7.2) is a real second oracle only while the incumbent lives, and finding 1 is what happens after it is deleted.

This is a wrong conformance approach, not an unimplemented detail. Put the slice model on the M1 gate. Keep lockstep as the emitter check. Delete or qualify the "can never disagree" claim.

The new schedule harness cites the unresolved delivery rule as an invariant: no notification after `close` returns (LLP 0001.003 §3.4), while LLP 0001.002 §11 also says a listener taken from a frozen snapshot still runs if it was closed during that delivery. The M0 program in §17.1 returns `s.handle()` from a `Scope.run` block that has ended. Those are the recorded defects. Building lockstep or `--schedules` before choosing them freezes an undefined trace as the witness shape.

## 4. The hole that was supposed to make translation incremental fails the whole package, and the translator does not emit it

LLP 0006.024 incorporates typed holes so a partial translation still typechecks callers, shows up as a task from `fire query context`, and refuses only the runs that reach the hole. LLP 0001.002 §3.3 and the grammar define a hole as the single token `todo`. The same section says a package that contains a hole cannot claim a build or a test pass. LLP 0001.004 §7.3 still emits `todo!("E_TRANSLATE_UNSUPPORTED: …")`, says that fails to compile, and says the translator never emits code it cannot type. That macro is not in the grammar, it is not a hole, and "fails to compile" contradicts "callers are checked against the signature."

The M0 translation probe exists to record constructs Fire lacks (LLP 0005 §4 item 1). Those constructs are holes. Under the package rule, one unsupported macro in a module means no shadowed run of the functions that did translate. At the volume LLP 0005 counted, that makes mechanical translation an all-or-nothing port, which is the method the inventory said cannot reach §8.4. This interaction was introduced by the incorporation: the decision table says the translator's `todo!` becomes the hole, and the targets spec was not changed to match.

Change: the translator emits a signature-complete `todo` hole. A test that does not reach a hole can pass and can record a `shadowed` claim. The package reports remaining holes and cannot claim completion. It can claim the items whose closures are complete.

## Direction

Do not accept. Confidence 0.74. The four contradictions are in the current text. The open performance question is whether a value display list at the portable/systems boundary can meet expose and exact2 frame budgets. That is unmeasured, and no Fire numbers exist.

Preserve these. One language for application and systems code, with Rust syntax where the semantics match. Second-class borrows, explicit resources, and capability values with no ambient authority. Product fixtures and difftests as the migration oracle. npm distribution and a narrow C ABI, with Swift, Kotlin, Objective-C, Contract, Quarry, and GPU/OS libraries retained. The experiment results that killed exhaustive schedule enumeration, solved storage, and regeneration-as-maintenance. Pilot as a reference executor, once something other than itself checks it. Debug and release sharing one observable behavior.

Smallest decisive experiments, before more toolchain surface:

1. Replay the meter default miss from LLP 0006.014 for a reviewer who is forbidden to open Fire. Give only the manifest, the evidence record, and the witness projection. The trial fails if that packet does not show the 8,192 versus 100,000 limit. That decides whether goal 1 has an artifact.
2. A two-page model, not a compiler. Page one is an executable semantics of notify, close, and scope, written from LLP 0001.002 §11 and §17.1, with the snapshot rule chosen one way. Page two is a typed sketch of an expose frame step: a portable scene object, a region scratch buffer, and a systems `present` of a shared immutable image, plus the `Arc` translation of that image. The trial fails if no legal profile assignment exists, or if the only legal assignment copies the scene on a path that cannot meet a frame budget on paper.
