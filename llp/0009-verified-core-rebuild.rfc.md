<a id="llp-0009-laser-rebuilt-from-a-verified-core"></a>

# LLP 0009: Laser rebuilt from a verified core

**Type:** RFC
**Status:** Draft
**Systems:** Language, Compiler, Pilot, Sunfish, Interop, Repository
**Author:** Claude (Opus 5.5), requested by ccheever
**Date:** 2026-10-24
**Implementer:** none, by design. This document frames a decision to be taken at a checkpoint (§7), after LLP 0002.003's scalar milestone; until then it asks only that the showcases record the evidence the checkpoint needs. It binds nothing ([RULES](../rules/RULES.md)).
**Related:** LLP 0000 and LLP 0000.000 (the goals this would re-found the language around), LLP 0001 (the current top-down design, which this would turn into source material), LLP 0001.018 and LLP 0007 (the v0 specification and implementation), LLP 0002 and LLP 0002.000 (Lean as the foundation; verifying a core of the existing language), LLP 0002.003 (the verified-and-fast showcases, the first layer of the tower proposed here), LLP 0001.017 (the remaining design weaknesses), LLP 0003.047 (verification infrastructure), LLP 0008 (the improvement loop), [NOT-DOING](../rules/NOT-DOING.md).

## Summary

[confirmed] ccheever, 2026-10-24, in conversation, after LLP 0002.003's second
panel pass: "we can completely redesign the language around this and throw
away everything that we have so far. we don't have to but its totally ok to.
if we are successful with these three showcases, could that be the foundation
of something where we grow it into a complete system that can compete with
rust and typescript?" Then: "make a top level RFC on laser rebuilt from a
verified core".

[inferred] The proposal. **Re-found Laser as a tower of layers, each defined
by a proved translation into the one below, with a pinned Arm64 instruction
semantics at the bottom and LLP 0002.003's showcase fragment as the first
layer above it.** A construct joins the language only with its translation
and the proof of that translation; until then it is outside the language or
labelled trusted. The language's definition is the Lean development; the
compiler is derived from it. The end state is a claim no incumbent makes:
**every Laser binary ships with a theorem relating it to its source's
meaning, with the trusted base printed, and agents pay for the proofs.**

[inferred] What this document does not do. It does not start a rewrite. The
showcases need today's front end to produce their frozen IR, and redesigning
before the first proof exists would be redesigning without evidence. It
proposes the architecture, the evidence that would justify adopting it, and
one checkpoint at which ccheever decides: after LLP 0002.003's S3, the
exact2 lexer proved to the machine words (§7).

[inferred] The honest answer to ccheever's question, which the rest of the
document elaborates. The three showcases would prove the bottom layer: a
designed low-level fragment, proved to machine words, at competitive speed.
That is necessary for a complete system and far from sufficient. Competing
with Rust also needs heap programs, mutation, concurrency and interop with
the same economics; competing with TypeScript needs a browser target,
incremental builds and an edit loop, which proofs do not supply. §6 is the
ladder of proof points that would show whether the economics hold as the
tower climbs.

## 1. Two directions now in the corpus

[observed] LLP 0001 and its specifications designed Laser top-down: a full
language (objects, values, regions, resources, effects, capabilities, async
tasks, contracts) specified first, with v0 implementing a subset in a Rust
toolchain of about 73,000 lines ([LLP 0007](0007-v0-implementation.plan.md)).
[LLP 0002.000](0002.000-full-verification-and-cheap-proofs.rfc.md), whose five
decisions ccheever accepted on 2026-10-23, then verifies that language by
retrofitting: a Lean semantics of a frozen core, theorems about it, a Lean
checker held equal to the Rust one, and the native path's emitters and the
system compiler named as trusted.

[observed] [LLP 0002.003](0002.003-validated-native-backend.rfc.md) goes the
other way for one artifact: a designed systems fragment with Lean semantics,
a near-identity lowering, and one theorem from the program's IR to the Arm64
instruction words, with no compiler trusted.

[inferred] The two directions meet in the middle and disagree about which end
defines the language. Top-down, the language is what the specification says
and the proofs chase it. Bottom-up, the language is what has been proved, and
the specification grows only as fast as the proofs. This document asks
whether, if the showcases succeed, the bottom-up direction should become the
architecture of the whole language.

## 2. The tower

```
  L4  application layer: objects, closures, generics, async tasks; JS and Wasm targets
        │ proved elaboration
  L3  safe heap programs: regions, owned values, reference-counted cells, second-class views
        │ proved elaboration
  L2  stateful systems code: records, enums, mutation, capabilities as values, I/O through them
        │ proved elaboration
  L1  the systems fragment of LLP 0002.003: buffers, explicit loads and stores, loops, 128-bit lanes
        │ proved near-identity lowering
  L0  pinned Arm64 instruction semantics (later: x86-64, RISC-V, Wasm)
```

[inferred] **The rule of growth.** Every construct above L1 is defined by its
translation into the layer below, and that translation is proved to preserve
meaning. The structural theorems (memory safety, effect soundness,
capability confinement, defined failure, determinism under fakes) are stated
at the layer where they are natural and carried down by the translations.
Growing *up* adds a layer or a construct with its proof; growing *sideways*
— a feature implemented without a proved translation — is not allowed,
except under an explicit `trusted` label that the audit prints, which is how
foreign code and early experiments enter.

[inferred] **Validation while a layer moves, proof once it settles.** A layer
under active design is held by translation validation per build (LLP
0002.003's method, and LLP 0002.000's differential testing before that); once
it stops moving, its translation is proved once, and per-build validation for
it is retired. This is how the tower avoids the moving-target problem every
panel seat raised against proving a changing IR: only the top layer moves at
any time.

[inferred] **What a program pays.** Translation correctness is the compiler's
theorem, proved once per layer, so an ordinary program pays nothing per build
for it. A program pays only for its own contracts (LLP 0002.000 P3–P5) and,
when it opts in, for searched kernels re-proved per variant (LLP 0002.003 S4).
This is the CakeML economics — a verified compiler, so programs inherit
correct compilation — with LLP 0002.003's addition that agents can search
for faster code inside proved primitives.

[inferred] **The definition is in Lean.** Each layer's syntax, typing and
semantics are Lean definitions; the reference interpreter is the executable
semantics; the conformance corpus is checked against it. The existing
specifications (LLP 0001.002–0001.004) become source material from which
layers are designed, not the definition.

## 3. The compiler's own implementation

[inferred] Three options, to be chosen at the checkpoint on the evidence of
the showcases:

| Option | Trusted for the compiler itself | Cost | Risk |
|---|---|---|---|
| (a) Keep the Rust front end; validate its output per build against the Lean layers (LLP 0002.000's round-trip printer, extended) | The Rust front end's parser and the round-trip check | Lowest; reuses v0 | Two implementations of each layer to keep equal |
| (b) Write the compiler in Lean, proved, compiled by Lean | Lean's kernel and Lean's code generator | Medium; the proofs and the compiler are one artifact | Compile speed of Lean-compiled code against goal 3; Lean's code generator in the trusted base |
| (c) Bootstrap: the compiler in Laser, proved, compiled by itself (CakeML's route) | Lean's kernel and the L0 semantics | Highest | Only possible once L4 exists; a long-term end state, not a starting point |

[inferred] The author's lean, before evidence: (b) for L0–L2 while the
showcases extend upward, with (a) kept for application code until L4 exists,
and (c) as the end state. Option (b) is what removes the front end from the
showcases' trusted base (LLP 0002.003 S6) and makes "proved from source"
literally true.

## 4. What carries over

[inferred] Much of the current design is unusually friendly to proof, which
is evidence that the rebuild would be a re-founding rather than a restart.

| Current element | Disposition | Why |
|---|---|---|
| Second-class views (borrows that cannot be stored or returned) | Keep, at L3 | Aliasing reasoning becomes local; Rust's stored lifetimes are what make Rust verification costly |
| Effect rows | Keep, at L2 | Frame conditions come from the signature, which is a large share of every program proof |
| Capabilities as values | Keep, at L2 | Confinement becomes a theorem of the type system |
| Value, frozen and owned semantics; defined traps; determinism under fakes | Keep | Simple memory models and total semantics |
| Resources and `using`; contracts; the P3 specification surface of LLP 0002.000 | Keep | Already designed for obligations |
| `object` types with reference counting and a cycle collector | Reconsider at L3 | The hardest memory model to prove; rung 5 used index arenas in every arm, which suggests regions and indices may cover most uses |
| Async tasks and the scheduler | Defer to L4 | Concurrency proofs are the most expensive item in the tower (§8) |
| Generics | L4, as proved monomorphisation | Elaboration to L3 per instance |
| The Lean semantics of `semantics/` and its differential tester | Keep; becomes the start of L2 | It already runs the lexer's tests |
| The ladder, goldens, examples, conformance corpus, improvement loop | Keep | Evidence and infrastructure, independent of the implementation |
| The C and Rust emitters and the Rust lowering pipeline | Retire once L1's lowering covers the programs that use them | Replaced by the proved lowering |
| Pilot | Decide at the checkpoint | Its role (immediate execution in the edit loop) could be filled by the Lean executable semantics if that is fast enough; LLP 0007's Pilot timings are the comparison |
| The 73,000-line Rust front end and checker | Depends on §3's choice | Kept under (a); a frozen reference oracle under (b) |

## 5. Competing with Rust, and with TypeScript

[inferred] **Rust.** The natural extension. The pitch: Rust's performance
ceiling; proofs instead of a type system as the source of safety, and
functional correctness where contracts are stated; and no compiler in the
trusted base. It matters most where vulnerabilities come from — parsers,
decoders, operating-system code — which is Exposé's ground and the
showcases' domain. What the tower must add: L2 and L3 with the same proof
economics as L1, interop through the C ABI and with Rust crates as trusted
foreign code, and compile times inside the loop's budgets.

[inferred] **TypeScript.** A separate front that the showcases do not
advance. TypeScript wins on iteration speed, UI work, npm and the browser;
proofs are a weaker selling point there. What the tower must add: L4's
application constructs, a Wasm target (whose official specification is
moving to SpecTec with a Lean backend begun,
[LLP 0003.047](0003.047-verification-infrastructure.research.md)) and a JS
target, incremental builds, and an edit loop as short as Pilot's. One
verified core could serve both fronts, but the TypeScript half is earned
separately, and the document does not claim otherwise.

## 6. The ladder of proof points

[inferred] Each step adds one hard thing and reports the same three numbers:
**proof cost per accepted line** (agent time and tokens per line of proved
code, the number the whole bet rides on), **runtime against the best
incumbent**, and **edit-loop latency** for a change to the step's program.

| Step | Adds | Program | Layer it proves |
|---|---|---|---|
| 1 | Byte scanning at speed | The exact2 lexer, UTF-8 validation, JSON, a decompressor ([LLP 0002.003](0002.003-validated-native-backend.rfc.md)) | L0–L1 |
| 2 | Mutation and data structures | Rung 5's B-tree with cursors, verified and fast | L2 |
| 3 | I/O through capabilities, a whole program | A command-line tool from exact2 (its formatter or dump tool) | L2 complete |
| 4 | The heap | A program whose data does not fit in arenas: the exact2 parser's AST with spans, or snapback4's in-memory index | L3 |
| 5 | Concurrency | An Exposé service or a scheduler | L3 with tasks |
| 6 | The application layer and the browser | A small snapback4 or exact2 UI component on Wasm or JS | L4 |

[inferred] **What would show the bet holding**: proof cost per line flat or
falling from step 1 to step 3, then rising by less than an order of magnitude
at steps 4 and 5, with agent effort per step shrinking as layers are reused.
**What would show it breaking**: a jump of an order of magnitude or more at
any step that further layer design does not bring down within two attempts.
That step is then where the tower stops, and below it Laser is a verified
systems language; above it, application code stays in the current design or
in TypeScript.

## 7. The checkpoint

[inferred] **When**: when LLP 0002.003's S3 reports, the scalar exact2 lexer
proved to the Arm64 words or the attempt stopped by its rule.

[inferred] **Evidence required then**, recorded by LLP 0002.003 as it goes:
S1's and S3's proof costs and re-proof costs; the fragment as designed, and
which current Laser features it kept, changed or dropped; how much of the
proof effort went into the composition theorem against the primitives; the
lexer's runtime against the §3.6 arms; and a measured compile time for a
Lean-compiled prototype of one layer translation, for §3's option (b).

[inferred] **The options**:

- **A. Continue as now.** Current Laser with LLP 0002.000's retrofitted
  verification; the showcases stay a separate track.
- **B. Re-found.** The tower becomes the architecture. The current toolchain
  is frozen as a reference oracle and test corpus and retired layer by
  layer; LLP 0001's design becomes source material; the loop's builds move
  to the tower's next step.
- **C. Hybrid.** The tower for systems code (L0–L3); the current toolchain
  for application code until L4 exists; the two meet at a trusted boundary
  the audit prints.

[inferred] The author's lean, before evidence: **B if S1 and S3 meet their
cost models; C if S1 succeeds but S3's composition cost is high; A if S1
fails.** The decision is ccheever's, taken to the panel with the evidence.

## 8. Risks

[inferred] Ranked.

1. **Proof cost for heap and concurrent code does not fall with agents.**
   Byte scanning is verification's best case; nobody has made heap-heavy,
   concurrent application code cheap to prove. §6 steps 4 and 5 test it,
   and its failure leaves a verified systems language, not a Rust and
   TypeScript replacement.
2. **Agent authoring of a proof-first language.** Languages built for proof
   (F\*, Dafny, Lean) are harder to write than Rust, and agents have far less
   training data for them. Goal 1 (agent-native) could suffer; the loop's
   change tasks measure it at each step.
3. **Compile speed.** Goal 3 against a Lean-compiled compiler and per-build
   validation of moving layers. Measured at the checkpoint.
4. **The products wait.** Re-founding delays exact2 and snapback4 adopting
   Laser; option C exists to bound that.
5. **Throwing away working progress.** The loop has eight rungs of evidence
   on the current design. §4 keeps the design elements and evidence; only
   the implementation is at stake.
6. **Trust in Lean.** Lean's kernel had soundness bugs found in 2026 and
   since fixed; alternative checkers exist ([LLP 0003.047 §1](0003.047-verification-infrastructure.research.md#1-the-lean-ecosystem-in-october-2026)).
   The tower's claims are only as good as the checker, so LLP 0002.000's
   alternative-kernel check applies to every layer.
7. **Specification fidelity.** A proved translation of a wrong specification
   is a proof of the wrong thing. LLP 0002.000's L0 discipline (independent
   review of statements, the exploit check) applies unchanged.

## 9. What it would displace

[inferred] Now: nothing. This is a Draft that frames a decision; the only
request is that LLP 0002.003 record the checkpoint's evidence.

[inferred] If option B is chosen at the checkpoint: LLP 0001's design and its
specifications become source material rather than the definition; LLP
0001.018's v0 specification and LLP 0007's plan are frozen as history; LLP
0002.000's retrofitting plan is superseded by layer-by-layer proofs (its
principles P1–P8 carry over); [NOT-DOING](../rules/NOT-DOING.md) loses "a
compiler backend of our own" and "a choice of implementation language or
compiler framework by implication from these tools", replaced by what the
tower defers; the improvement loop's next builds are §6's steps. The root
LLP 0000 would be revised to describe Laser as the tower.

## 10. Open questions

1. Is L2 the right place for capabilities, or must they wait for L3's heap
   to be useful in real programs?
2. Does the Wasm target sit at L1 (a second instruction semantics beside
   Arm64) or at L4 (an application target)? SpecTec's Lean backend may decide
   it.
3. How does foreign code (Rust crates, C libraries, npm packages) enter: as
   trusted L2 capabilities with contracts, or only at L4?
4. Can Pilot's edit-loop role be met by the Lean executable semantics, or
   does the tower need a separate fast interpreter, itself validated?

## 11. Decisions asked of ccheever

1. Accept this as a Draft framing; no work beyond LLP 0002.003 until the
   checkpoint.
2. Ask LLP 0002.003 to record the evidence §7 lists as it goes.
3. Take the checkpoint decision (A, B or C) to the panel with that evidence,
   rather than reviewing this framing now.

[observed] To add this document to `llp/current/` under the fifteen-link
cap, the link to [LLP 0001.019](0001.019-six-composition-improvements.rfc.md)
was removed on 2026-10-24. Its six improvements are implemented and recorded
in LLP 0007's third iteration, it remains linked from LLP 0007 and LLP
0002.000, and its status is unchanged. Restoring it is one symlink.
