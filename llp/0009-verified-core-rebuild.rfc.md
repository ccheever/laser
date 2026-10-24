<a id="llp-0009-laser-rebuilt-from-a-verified-core"></a>

# LLP 0009: Laser rebuilt from a verified core

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Pilot, Sunfish, Interop, Repository
**Author:** Claude (Opus 5.5), requested by ccheever
**Date:** 2026-10-24
**Revision:** Claude (Opus 5.5), 2026-10-24, after one panel pass (GPT, xAI, Claude; §12): the single re-founding checkpoint replaced by one decision per layer, with the hybrid as the working path and re-founding as its limit rather than a vote; "only the top layer moves" replaced by conservative extension of lower layers through explicit semantic interfaces, with a platform floor, a concurrency floor and separate target backends; the bet's metric split into one-time layer cost (budgeted) and per-program marginal cost (gated); the ladder's mutation and heap steps respecified by the properties they must exercise; an explicit stance on optimization; the rebuild justified only by measured obstacles in the current design.
**Implementer:** none, by design. This document frames decisions taken one layer at a time (§7), the first after LLP 0002.003's scalar milestone; until then it asks only that the showcases record the evidence §7 lists. It binds nothing ([RULES](../rules/RULES.md)).
**Related:** LLP 0000 and LLP 0000.000 (the goals), LLP 0001 (the current top-down design), LLP 0001.018 and LLP 0007 (the v0 specification and implementation), LLP 0002 and LLP 0002.000 (Lean as the foundation; verifying a core of the existing language), LLP 0002.003 (the verified-and-fast showcases, the first layer of the tower), LLP 0001.017 (remaining design weaknesses), LLP 0003.047 (verification infrastructure), LLP 0008 (the improvement loop), [NOT-DOING](../rules/NOT-DOING.md). Reviews: [panel input](reviews/0009-verified-core-rebuild.panel-input.md), [GPT](reviews/0009-verified-core-rebuild.astra.md), [xAI](reviews/0009-verified-core-rebuild.grok.md), [Claude](reviews/0009-verified-core-rebuild.fable.md).

## Summary

[confirmed] ccheever, 2026-10-24, in conversation, after LLP 0002.003's second
panel pass: "we can completely redesign the language around this and throw
away everything that we have so far. we don't have to but its totally ok to.
if we are successful with these three showcases, could that be the foundation
of something where we grow it into a complete system that can compete with
rust and typescript?" Then: "make a top level RFC on laser rebuilt from a
verified core", and, for this review, "have the panel review the RFC and
sanity check it".

[inferred] The proposal, as revised. **Grow a verified core under Laser one
layer at a time, each layer defined by a proved translation into the layer
below, starting from LLP 0002.003's systems fragment over a pinned Arm64
instruction semantics.** The current front end and toolchain stay, as the
producer of programs the core does not yet cover and as the oracle the core
is tested against. Each time a layer is proved, a decision is taken whether
to build the next one (§7). If every layer holds its economics, the core
eventually covers the language and the current implementation retires: the
re-founding ccheever offered becomes the limit of this process, not a vote
taken on early evidence.

[inferred] The end state is a claim no incumbent makes: **every Laser binary
ships with a theorem relating it to its program's meaning, the trusted base
printed, and agents pay for the proofs.**

[inferred] The honest answer to ccheever's question. The three showcases
would prove the bottom layer — a designed fragment, proved to machine words
at competitive speed — and would show that agents can produce such proofs.
That is necessary for a complete system and far from sufficient. It does not
show that the current language obstructs verification (the same verified
backend can serve today's front end), nor that heap programs, interaction
with an operating system, concurrency or the browser keep the same
economics. Every panel seat made this point (§12). §6 is the ladder that
would show it, one layer and one property at a time.

## 1. Two directions now in the corpus

[observed] LLP 0001 and its specifications designed Laser top-down: a full
language specified first, with v0 implementing a subset in a Rust toolchain
of about 73,000 lines ([LLP 0007](0007-v0-implementation.plan.md)).
[LLP 0002.000](0002.000-full-verification-and-cheap-proofs.rfc.md), whose five
decisions ccheever accepted on 2026-10-23, verifies that language by
retrofitting: a Lean semantics of a frozen core as the definition, theorems
about it, a proved lowering to the native IR, and the emitters and system
compiler named as trusted.

[observed] [LLP 0002.003](0002.003-validated-native-backend.rfc.md) goes the
other way for one artifact: a designed systems fragment with Lean semantics,
a near-identity lowering, and one theorem from the program's IR to the Arm64
instruction words, with no compiler trusted.

[inferred] The difference between the two is smaller than it first looks
(Claude seat, §12). LLP 0002.000 already makes Lean the definition and
proves the lowering. What this document adds is three separable things: proof
down to machine words (which LLP 0002.003 already does for one artifact); a
gate rule that a construct enters the verified core only with its proof;
and an order of growth from the bottom up, deferring the constructs whose
proofs are least known (objects, async). Each can be adopted on its own.

## 2. The tower

```
  targets:  Arm64 (first)   ·   Wasm   ·   JS            separate backends, each with its own semantics
            ───────────────────────────────────────────
  L4  application layer: objects, closures, generics, async tasks
        │ proved elaboration
  L3  shared heap: independent lifetimes, sharing, reclamation; second-class views
        │ proved elaboration
  L2  local mutation and whole programs: records, enums, arenas, capabilities, I/O
        │ proved elaboration
  L1  the systems fragment of LLP 0002.003, extended conservatively (§2.2)
        │ proved near-identity lowering
  L0  instruction semantics, extended by floors (§2.2)
```

### 2.1 The rule of growth

[inferred] Every construct in the verified core is defined by its translation
into the layer below, and that translation is proved to preserve the
properties the layer's interface states (§2.3). A construct without a proved
translation is outside the core: it is produced by the current toolchain and
labelled `trusted` in the audit, which is how the products' code, foreign
code and experiments live until the core reaches them.

[inferred] A layer under active design is held by translation validation
per build; once its design settles, its translation is proved once and the
per-build validation retired. A program then pays nothing per build for
translation correctness at that layer.

### 2.2 Lower layers grow; they do not stay frozen

[inferred] The first draft claimed that only the top layer moves. Every seat
showed it false (§12): the showcases pin a sequential, user-space instruction
semantics and a theorem that the image touches only the caller's buffers and
its own stack, and upper layers need more from the floor. The property that
does hold, and is workable, is **conservative extension**: a lower layer
grows by adding constructs and cases, and every theorem already proved
remains true of programs that do not use the new ones. Lower layers are
designed for that from the start (constructor-indexed semantics, proofs by
case), and the cost of one extension is measured before L2 begins (§7).

[inferred] The floors, each a semantic extension of L0 and L1 with its own
conformance record, added when a ladder step needs it:

- **The sequential floor**: user-space integer and vector instructions, a
  fixed buffer-and-stack contract. What the showcases pin.
- **The platform floor**: a call convention with spills, an address space,
  allocation, and system calls or a capability runtime. Required before any
  whole-program claim (step 3).
- **The concurrency floor**: interference, memory ordering on Arm's model,
  traps and address spaces for Exposé. Required before step 5.

[inferred] **Targets are separate backends.** Wasm and JS are not
application constructs above an Arm64 foundation; each is a target with its
own semantics (Wasm's moving to SpecTec with a Lean backend begun,
[LLP 0003.047](0003.047-verification-infrastructure.research.md)) and its own
lowering from the layers that use it.

### 2.3 Interfaces, not only refinement

[inferred] A sequential input/output refinement does not by itself preserve
capability confinement or safety under interaction with other code (GPT
seat). Each layer therefore states an interface: its runtime state, how
external interaction and interference enter, and which properties each
translation preserves (input/output behaviour, memory footprint,
confinement, defined failure). Theorems are stated against those interfaces,
which is what lets a lower layer extend without reopening the proofs above
it.

### 2.4 Where optimization lives

[inferred] The first draft had no optimizer, and a near-identity lowering is
`-O0` for anything not hand-written (Claude seat). Elaborating objects,
closures and generics through three layers with no inlining or scalar
replacement would run several times slower than Rust. The stance, until
evidence forces another: **explicitness through L3**, Zig-like — the layers
are designed so that ordinary code written in them lowers to fast code
without an optimizer, and agents write that code; per-program search inside
proved primitives covers hot kernels. Step 2 reports its runtime through the
tower against the current C emitter at `-O3`; a gap above about 1.5× means
the core needs an optimizer, and the choice between a proved optimizer
(CompCert's years), a validated one (paid per build) or none (L4 slow by
construction) is taken then, explicitly.

## 3. The compiler's own implementation

[inferred] Three options, chosen layer by layer on evidence:

| Option | Trusted for the compiler itself | Cost | Risk |
|---|---|---|---|
| (a) Keep the Rust front end as the producer; validate its output per build against the Lean layers (LLP 0002.000's round-trip printer, extended) | The Rust front end's parser and the round-trip check | Lowest; reuses v0 | Two implementations of each layer to keep equal |
| (b) Write each layer's translation in Lean, proved, compiled by Lean | Lean's kernel and Lean's code generator | Medium | Compile speed against goal 3 |
| (c) Bootstrap: the compiler in Laser, proved, compiled by itself (CakeML's route) | Lean's kernel and the instruction semantics | Highest | Only possible once L4 exists |

[inferred] The working path is (a) for everything outside the core and (b)
for each layer as it is proved; (c) is an end state.

## 4. What carries over

[inferred] Much of the current design is friendly to proof, which is why the
working path keeps it and changes a construct only when a ladder step
measures it as an obstacle (GPT seat: success would not show that the
current design obstructs verification).

| Current element | Disposition | Why |
|---|---|---|
| Second-class views | Keep, at L3, introduced together with their theorem | Aliasing reasoning becomes local |
| Effect rows | Keep, at L2 | Frame conditions come from the signature |
| Capabilities as values | Keep, at L2, with confinement stated in the interface (§2.3) | Confinement as a theorem |
| Value, frozen and owned semantics; defined traps; determinism under fakes | Keep | Simple memory models and total semantics |
| Resources and `using`; contracts; LLP 0002.000's P3 specification surface | Keep | Already designed for obligations |
| `object` types with reference counting and a cycle collector | Reconsider at L3 if step 4 measures them as the obstacle | The hardest memory model to prove; rung 5 used index arenas in every arm |
| Async tasks and the scheduler | L4, after the concurrency floor | The most expensive proofs in the tower |
| Generics | L4, as proved monomorphisation | Elaboration per instance |
| `semantics/` and its differential tester | Keep; the start of L2 | It already runs the lexer's tests |
| The ladder, goldens, examples, conformance corpus, improvement loop | Keep | Evidence and infrastructure |
| The current front end, checker, Pilot, and C and Rust emitters | Keep as producer and oracle; each retires when the core covers what it does | Option (a) of §3 |

## 5. Competing with Rust, and with TypeScript

[inferred] **Rust.** The pitch: Rust's performance ceiling; proofs instead of
a type system as the source of safety, and functional correctness where
contracts are stated; no compiler in the trusted base. It matters most where
vulnerabilities come from — parsers, decoders, operating-system code. What
the tower must add: L2 and L3 with acceptable per-program cost, the platform
and concurrency floors, interop through the C ABI and with Rust crates as
trusted foreign code, compile times inside the loop's budgets, and runtime
within §2.4's bound without a general optimizer or with one chosen
explicitly.

[inferred] **TypeScript.** A separate front the showcases do not advance.
TypeScript wins on iteration speed, UI work, npm and the browser; proofs are
a weaker selling point there. What the tower must add: L4, the Wasm and JS
backends, incremental builds and an edit loop as short as Pilot's. One
verified core could serve both fronts; the TypeScript half is earned
separately.

## 6. The ladder of proof points

[inferred] Each step adds one hard property, names the program that must
exercise it, and reports the measures of §6.1.

| Step | Property it must exercise | Program | Layer, floor |
|---|---|---|---|
| 1 | Byte scanning at competitive speed | The exact2 lexer, UTF-8 validation, JSON, a decompressor ([LLP 0002.003](0002.003-validated-native-backend.rfc.md)) | L0–L1, sequential floor |
| 2 | Local mutation without aliasing; a non-identity elaboration | An arena of owned entries or a buffer builder, with the L2-to-L1 elaboration proof as the artifact; then rung 5's B-tree written over index arenas | L2 |
| 3 | A whole program interacting with its environment | A command-line tool from exact2 (its formatter or dump tool) | L2, platform floor |
| 4 | Sharing, independent lifetimes and reclamation — stated as required properties, so a program that fits an arena does not count | A structure with shared nodes and independent lifetimes, chosen to force them (for example a cache or index with shared entries from snapback4); B-tree cursors return here, with the view theorem that discharges them | L3 |
| 5 | Interference and memory ordering | An Exposé service or a scheduler | L3 with tasks, concurrency floor |
| 6 | The application layer on a second target | A small snapback4 or exact2 UI component | L4, Wasm or JS backend |

### 6.1 What each step measures

[inferred] The first draft's single metric, proof cost per accepted line,
mixed costs that behave differently (every seat, §12). Each step now reports
them apart:

- **Layer investment** (one-time): agent effort to prove the layer's
  translation and its interface theorems. Judged against a budget for the
  tower set at the first decision; a costly layer can be a sound investment.
- **Marginal program cost** (per program, gating): what the *second* program
  at a settled layer pays — its contract proofs, any per-build validation,
  and certification latency. Measured on a held-out client that reuses the
  layer, never on the program that built it.
- **Maintenance cost** (per change, gating): effort to keep proofs and
  certification valid through representative product changes and through one
  language-feature change at that layer.
- **Runtime** against the best incumbent and against the C emitter at `-O3`
  (§2.4), and **edit-loop latency** for a change to the step's program.

[inferred] Line counts are reported as description only. **Stop rules apply
to marginal program cost and maintenance cost**: if either is out of
proportion to the same change in the incumbent language and two redesigns of
the layer do not bring it down, the tower stops at the layer below, and Laser
is a verified language up to that layer with the current toolchain above it.
**Budget rules apply to layer investment.**

## 7. Decisions, one layer at a time

[inferred] There is no single re-founding checkpoint. The first draft
proposed one after LLP 0002.003's S3 and an author's rule mapping its results
to options A, B or C; every seat found that S3's evidence is about L1 only
and cannot separate them (§12). Instead, each step of §6 ends with one
decision: **extend the core by the next layer, or stop here.** The current
toolchain remains the producer and oracle throughout. That is the hybrid
(the first draft's option C) as the working path; re-founding (option B) is
what the hybrid becomes if every layer holds; continuing without the core
(option A) is what remains if the first decision is to stop.

[inferred] **The first decision**, when LLP 0002.003's S3 reports, asks
only: adopt and generalise the verified backend, and build L2 next? Evidence
it needs, recorded by LLP 0002.003 as it goes:

- S1's and S3's proof costs, split as §6.1 splits them (layer investment
  against the lexer's own obligations);
- the marginal cost of a second L1 program once the lexer's lowering exists
  (UTF-8 validation), which is the first true marginal measurement;
- the cost of one conservative extension of pinned L1 — one construct the
  lexer does not use, its lowering rule, and re-establishing the composition
  theorem — which predicts L2 better than anything else S3 produces;
- the cost of one non-identity elaboration into L1 (a mutable record, or an
  arena with bounds-checked indices);
- the lexer's runtime against LLP 0002.003's arms and the C emitter at `-O3`;
- what the proved artifact covers: if the lexer's core was narrowed to spans
  and refusals, the decision text says so and no one reads it as the product
  lexer.

[inferred] A vector-proof failure at S1 does not select stopping on its own
when the scalar route is viable (GPT seat); the scalar lexer is still L1.

[inferred] **Before the current toolchain is frozen** (the first draft's B),
three things must exist: a reusable translation theorem that covers programs
other than the one it was built with; a second, materially different client
at the highest proved layer; and representative product changes carried
through the core at acceptable maintenance cost. ccheever decides, with the
panel and that evidence.

## 8. Risks

[inferred] Ranked.

1. **Marginal proof cost for heap and concurrent code does not fall with
   agents.** Steps 4 and 5 test it; failure leaves a verified systems
   language below L3 and the current design above it.
2. **The core is slow without an optimizer.** §2.4's 1.5× trigger forces the
   choice early, at step 2.
3. **Lower-layer extension costs more than conservative extension promises.**
   The first decision measures one extension before L2 starts.
4. **Agent authoring of proof-oriented layers.** Languages built for proof
   are harder to write, with less training data; the loop's change tasks
   measure goal 1 at each step.
5. **Compile speed.** Goal 3 against Lean-compiled translations and per-build
   validation of moving layers.
6. **The products wait.** The hybrid path keeps them on the current toolchain
   until the core covers their code.
7. **Trust in Lean.** Lean's kernel had soundness bugs found in 2026 and since
   fixed ([LLP 0003.047 §1](0003.047-verification-infrastructure.research.md#1-the-lean-ecosystem-in-october-2026));
   LLP 0002.000's alternative-kernel check applies to every layer.
8. **Specification fidelity.** LLP 0002.000's L0 discipline applies
   unchanged.

## 9. What it would displace

[inferred] Now: nothing. This is a Draft; the only request is that LLP
0002.003 record the first decision's evidence.

[inferred] As layers are proved: each retires the part of the current
toolchain it covers (emitters first, then lowering, then front-end pieces,
per §3); LLP 0002.000's retrofitting plan is carried out layer by layer
rather than for a frozen core of the current language (its principles P1–P8
carry over); [NOT-DOING](../rules/NOT-DOING.md)'s "a compiler backend of our
own" moves with LLP 0002.003's S3.

[inferred] Only if the toolchain is frozen (§7's last paragraph): LLP 0001's
design and specifications become source material rather than the
definition; LLP 0001.018 and LLP 0007 are frozen as history; the root LLP
0000 is revised to describe Laser as the tower.

## 10. Open questions

1. Is L2 the right place for capabilities, or does their confinement
   theorem need the platform floor first?
2. How does foreign code (Rust crates, C libraries, npm packages) enter the
   interfaces of §2.3: as trusted capabilities with contracts at L2, or only
   at L4?
3. Can Pilot's edit-loop role be met by the Lean executable semantics, or
   does the core need a separate validated fast interpreter?
4. What total budget for layer investment makes the tower worth it?

## 11. Decisions

[confirmed] ccheever, 2026-10-24, on the revised draft: (1) "yesh" to
accepting the framing as a Draft — a verified core grown one layer at a time
under the current toolchain, re-founding as its limit; (2) "yeah" to asking
LLP 0002.003 to record the first decision's evidence (§7); (3) on the budget
for layer investment, "leave it unless you have a good idea of budget". The
document stays Draft: its [inferred] rationale is not individually ratified,
as with LLP 0002.000. None of the three assigns an implementer or a date.

[inferred] The budget is left to the first decision, because no number set
before S3 would rest on evidence. The proposed form, for that decision to
fill in: each later layer's investment is budgeted as a multiple of L1's
measured investment (S1 plus S3), with a cap on the tower's total, and the
multiple is revised at each layer decision from what the previous layer
actually cost.

[observed] To add this document to `llp/current/` under the fifteen-link
cap, the link to [LLP 0001.019](0001.019-six-composition-improvements.rfc.md)
was removed on 2026-10-24. Its six improvements are implemented and recorded
in LLP 0007's third iteration, it remains linked from LLP 0007 and LLP
0002.000, and its status is unchanged. Restoring it is one symlink.

## 12. Panel review of 2026-10-24

[observed] One pass, three seats (GPT `gpt-6-astra` at max, Claude
`claude-fable-5-1` at xhigh, xAI `grok-4.7` at xhigh), mutually blind, on the
first draft at repository commit `03893b6`, with excerpts of LLP 0002.003 and
LLP 0002.000. Muse's quota was exhausted until 2026-10-26. Verdicts on the
framing: GPT "yes, changed", expects C, 80; Claude "yes, changed", expects C,
65; xAI "sound if changed", expects A as the checkpoint was defined, 72. The
packet and each response are in `llp/reviews/`.

[inferred] Raised by all three, and adopted:

1. **S3 cannot decide between A, B and C.** Its evidence is about L1 only;
   re-founding on it, or adopting L2–L3 as the architecture before their
   proofs exist, broke the document's own growth rule. → §7: one decision
   per layer; the hybrid as the working path; re-founding as its limit, with
   three preconditions before the toolchain is frozen.
2. **"Only the top layer moves" does not hold.** Allocation, system calls,
   call conventions, interference and other targets change the floor. → §2.2
   conservative extension and floors; §2.3 interfaces; Wasm and JS as
   separate backends; the cost of one extension measured at the first
   decision.
3. **Proof cost per line cannot carry the decision.** It mixes one-time layer
   cost with per-program cost, and every step builds a layer, so the series
   never sees the dividend. → §6.1: layer investment (budgeted), marginal
   program cost on a held-out second client and maintenance cost (gated),
   lines descriptive only.

[inferred] Raised by two, and adopted: the ladder's steps did not force the
properties they claimed to test — B-tree cursors are an aliasing problem whose
discharge arrives at L3 (xAI), and an AST with spans fits an arena (GPT). →
§6: steps specified by required properties; step 2 is local mutation with
the elaboration proof as the artifact; cursors move to step 4 with the view
theorem.

[inferred] Single-seat points, checked:

- Claude: the tower had no optimizer; near-identity lowering is `-O0`.
  Held up: CompCert, the one verified compiler with competitive code, spent
  years on verified optimizations, and LLP 0002.003's S0 already measures the
  `-O0`/`-O3` gap. Adopted as §2.4.
- Claude: A and B differ less than the draft said; the new parts are three
  separable decisions. Held up against LLP 0002.000's text; adopted in §1.
- GPT: success would not show that the current design obstructs
  verification; the verified backend can serve today's front end. Held up;
  adopted as the working path and in §4's rule that a construct changes only
  when measured as an obstacle.
- GPT: an S1 vector failure should not select A while the scalar route is
  viable. Adopted in §7.
- xAI: a scanning-core proof must not be read as the product lexer. Adopted
  in §7's evidence list.

[inferred] Split, recorded: the seats differ on the expected outcome — GPT
and Claude expect the hybrid, xAI expected A under the first draft's
checkpoint and, under the revised one, would read the hybrid as "the proved
fragment is a backend" until L2 is proved. The revision makes that reading
the starting point, so the split is now only about how far the tower will
climb, which §6 measures.

[inferred] No second pass: the panel changed the decision structure, not the
direction (all three accepted the framing with changes), and the skill
reserves a second pass for a changed direction.
