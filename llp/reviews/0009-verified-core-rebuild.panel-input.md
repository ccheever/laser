# LLP 0009 — panel input (frozen packet)

**Document:** [LLP 0009](../0009-verified-core-rebuild.rfc.md), the draft of 2026-10-24 before review
**Date:** 2026-10-24 (Pacific)
**Seats asked:** GPT (codex exec, gpt-6-astra, max, read-only), Claude (claude -p, claude-fable-5-1, xhigh), xAI (grok, grok-4.7, xhigh). Muse's quota was exhausted until 2026-10-26T00:00:00Z (refused earlier the same day), so the panel sat three.
**Method:** `panel` skill; all seats mutually blind; one pass on this exact text; repository at 03893b6d9353a5eac83bcc664354dcfebaafe894
**Packet SHA-256:** `f99a7af57d4c5e4ccf57482c5f4a2148311a00d5d9c3fd92cc3f6e61bdb6977a`

[observed] The text every seat received, unabridged:

---

IMPORTANT: you have no tools in this session; every tool call will be denied. Review from the text below only.

You are one reviewer on a panel. Do not spawn agents, clone anything, run remote
commands, or edit files. Read only.

Context. Laser is a new programming language being designed and built almost entirely
by AI agents under ccheever's direction, in a repository of "LLP" design documents.
Its five goals: extremely agent-native (agents write and read Laser; humans review
specs, tests, contracts); a very high performance ceiling; fast development and
compilation; replacing Rust and TypeScript in three products (exact2, snapback4, and
the Exposé operating system), which run mostly on Arm64; and being as cheap as
possible to verify formally. Laser v0 exists: a ~73,000-line Rust toolchain (checker,
reference interpreter Pilot, a native path lowering to C or Rust), a Lean 4 executable
semantics of a core in progress, and an "improvement loop" (LLP 0008) that has run
eight rungs of real programs against Rust/Zig incumbents.

Earlier today, LLP 0002.003 (excerpted below, after two panel passes) set up a ladder
of showcases: the exact2 lexer proved from its IR down to Arm64 instruction words with
no compiler trusted, then UTF-8 validation, JSON and a decompressor. ccheever then said
the language can be completely redesigned around this and everything so far thrown
away if that is right, and asked whether success could become the foundation of a
complete system that competes with Rust and TypeScript. The document under review,
LLP 0009, is the answer: a Draft RFC that frames that decision for a checkpoint after
the lexer's proof, rather than starting a rewrite.

ccheever asked the panel to review it and sanity-check it. Report only fundamental
issues: a wrong premise, a wrong architecture, a load-bearing assumption that does not
hold, a materially simpler or stronger plan, a constraint that breaks it, a
misjudged checkpoint or evidence set, or claims that do not survive scrutiny. At most
five, most serious first. For each: the issue, why it is fundamental, and what you
would do instead.

Do not report nitpicks, naming, edge cases, or details that implementation will
surface. If you have no fundamental concerns, say so — that is a useful answer. State
whether the framing is sound (yes / yes, changed / no), which checkpoint option
(A, B or C in §7) you currently expect the evidence to favour and why, and your
confidence as a number from 0 to 100.

===== THE DOCUMENT UNDER REVIEW: LLP 0009 =====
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

===== CONTEXT: LLP 0002.003 (third revision), Summary through §3.2, and its stage table =====
## Summary

[confirmed] ccheever, 2026-10-24, in conversation, in order: he objected to
advice to keep LLVM that "every other project I've looked at that is similar
has lots of inefficiencies that an AI can improve on", and named "an LLVM
replacement where everything is formally checked". After the first panel pass
narrowed that, he said: "I am more interested in a compelling result than
something practical, so something bold that can really be verified and might
be really fast in certain situations feels more interesting than something
that is just reasonably good across the board." On platforms: "We can run it
mostly on Arm64." On targets: "the exact2 lexer is a good start, and if we
achieve success there, then we do JSON and UTF-8 next after that, and then a
decompressor."

[inferred] The claim, stated so it can fail, as corrected by the second
panel pass:

> **Branchy byte-scanning code, written in a general-purpose language by
> agents and proved by agents, with one Lean theorem stating that the Arm64
> instruction words that run refine the program's semantics on every input
> — no C compiler, LLVM, assembler or linker trusted — at speed competitive
> with the best unverified implementations.**

[inferred] What is new and what is not. Verified code at hand-assembly speed
exists: Vale and EverCrypt ship verified Arm and x64 assembly near OpenSSL
speed, Jasmin compiles verified cryptographic code through a verified
compiler, Fiat-Crypto's generated arithmetic replaced hand-written code in
BoringSSL, AWS-LC's SHA-2 is proved on Arm64 words, and CakeML is proved down
to machine words on ARMv8 (the second pass's Claude seat; the author
confirms these from knowledge, unsourced here). All of them are cryptography
or a functional language, in a special-purpose source or DSL, with human
proof engineers. What has not been shown, to the author's knowledge, is
**branchy byte scanning — lexers, validators, parsers, decompressors — from
a general-purpose language, written and proved by agents, at competitive
speed.** Those precedents also answer the design question: every one proved
structured source code and lowered it predictably, rather than validating
free-form machine code after the fact. This revision does the same.

[inferred] The ladder of showcases, and what each carries:

1. **The exact2 lexer — the trust showcase.** One end-to-end theorem for a
   real product lexer, with its speed reported honestly against strong arms.
   Its serial indentation and bracket state, and per-token output, make
   "faster than the best" the wrong headline for it (§1).
2. **UTF-8 validation — the speed showcase.** Nearly all its work is the
   vector kernel; the bar is parity with simdutf plus a proof. Its S0
   measurement runs beside the lexer's (decision 2).
3. **JSON parsing** against simdjson, then **a decompressor**, each with its
   own bar, per ccheever's order.

## 1. Where the lexer stands

[observed] The exact2 lexer is ladder rung 2: an indent-aware lexer for
exact2's declarative language, specified in `ladder/02-lexer/SPEC.md`, with
23 public and 9 withheld goldens produced by the incumbent. The Laser arm is
`ladder/02-lexer/laser/lexer.lsr` (472 lines); the fresh Rust arm is
`ladder/02-lexer/rust/src/lib.rs` (453 lines). Its required interface is
`TokenKind { Ident(string), Number(f64), Str(string), Template(string),
Punct(string), … }`: an owned string per identifier, string and template,
and a 64-bit float per number. A number with an exponent that is not finite
is the refusal `syntax-bad-number`, and any refusal replaces the token list.

[observed] It already runs natively and in the Lean semantics. Build 1 made
`laser build --target native` match all 23 public and 9 withheld goldens on
both emitters ([LLP 0008](0008-improvement-loop.rfc.md), Build 1 step 1). The
stage-0 semantics runs the lexer's eligible tests with the same results as
Pilot: "Lexer: 25/25 equal" (28 tests, 3 refused as outside the core;
[LLP 0002.001](0002.001-semantics-stage-0.plan.md)). That is differential
testing, not proof.

[observed] The only runtime numbers measure something else. On the 330 KB,
24,400-line benchmark input, at load averages of 155–290: Laser native C
504 ms, Rust emit 837 ms, the fresh Rust arm 480 ms, the incumbent's dump
tool 938 ms (LLP 0008, Build 1 step 1).

[inferred] Those runs are dominated by process start, JSON output and float
formatting under heavy load, and are not a baseline. On the lexing itself,
the input averages about 13 bytes per line with several tokens per line, so
per-line indentation state and per-token output are a large share of the
work and vector classification a smaller one; simdjson's own profile has
the same shape, with its serial stage setting the headline (second pass,
Claude seat). Hence the lexer carries the trust headline and UTF-8
validation the speed headline.

## 2. The precedents and the route they point to

[observed] From the corpus's research, with sources there
([LLP 0003.047 §2–3](0003.047-verification-infrastructure.research.md#2-target-and-isa-semantics),
[LLP 0003.015](0003.015-llvm-and-mlir.research.md#cranelift-as-a-design-point)):
LNSym is an Armv8 symbolic simulator in Lean with conformance tests against
AArch64 hardware (published for SHA-2 on Neoverse cores), used to prove
AWS-LC's SHA-2 assembly; Sail 0.20.2 has a Lean backend and Arm's ASL-derived
models; Crocus verified Cranelift's aarch64 lowering rules and found that
verified rules still leave bugs in their composition; regalloc2 ships with a
symbolic checker; Alive2 validates LLVM's optimizations on straight-line or
bounded code.

[inferred] The route the precedents point to, and this revision takes:

- **Prove structured source, lower it predictably.** Vale, Jasmin and
  Fiat-Crypto prove programs in a language whose lowering is close to the
  identity — locals are registers, loads and stores are explicit, nothing
  depends on an optimizer — so the proof of the source carries to the
  machine code cheaply. Laser gets a designed systems fragment of that kind
  (§3.2), including 128-bit lanes and the dozen NEON operations a byte
  classifier needs, with Lean semantics as bit-vector definitions.
- **Fixed proved primitives, search above them.** LNSym's Arm64 vector proofs
  are large proofs of fixed routines, not a daily search. Search therefore
  varies Laser-level composition (which the fragment semantics covers), and
  re-proof per variant happens in Laser, not on machine words. A
  superoptimizer is confined to straight-line blocks, where SMT equivalence
  checking is routine.
- **One theorem on the words is the gate.** Local rule proofs and an
  allocator checker help produce candidates; they do not compose into the
  claim on their own, which is Crocus's lesson. The artifact ships only when
  the theorem of §3.1 is checked by Lean's kernel.

## 3. The showcase design

### 3.1 The theorem and its trusted base

[inferred] The gate for each artifact is one Lean theorem: **for every input
satisfying the entry contract, the encoded Arm64 instruction words of this
image, run under the pinned ISA semantics from the contract's start state,
refine the pinned fragment semantics of this program's IR on that input** —
same output buffer contents, same refusals in the same order, same
termination, and no reads or writes outside the contract's buffers and the
image's own stack. Tests, goldens and the audit are evidence beside it, not
substitutes.

[inferred] The claim starts at the frozen IR, not at `lexer.lsr`. The Laser
front end (parser, checker, lowering to the fragment IR) is part of an
unverified 73,000-line toolchain, and the source-to-IR link is LLP 0002.000's
L1′, not closed here. So the lexer's fragment IR is checked into the
repository in readable form, beside its Laser source, as the reviewed
specification; the fragment's surface syntax is kept close to one-to-one
with that IR so the gap is reviewable by eye. Proving the front end for the
fragment is a later stage (§4, S6).

[inferred] For the artifact, `laser audit` prints a trusted base of exactly:
Lean's kernel; the Arm64 instruction semantics at a pinned revision with its
conformance record on the Apple core the benchmark uses; the fragment
semantics and the theorem statement; the fragment IR as the specification
(with the Laser source and goldens as its readable companions); the entry
contract (calling convention, buffer layout, padding); the Laser front end,
named as trusted until S6; and the loader that maps the image. Not in it: any
C compiler, LLVM, rustc, assembler or linker.

### 3.2 The fragment: a designed systems sub-dialect

[inferred] Not "whatever the lexer happens to use" but a designed subset
whose naive lowering is near hand code (second pass, Claude seat): explicit
locals mapped to registers, explicit loads and stores, fixed-size arrays and
caller-supplied buffers, integers and bit operations, loops with explicit
bounds, 128-bit lanes with table lookup, comparison, mask extraction and
lane shifts, and no allocation inside the artifact. Its Lean semantics is
pinned at one revision; the improvement loop keeps changing the rest of
Laser without it.

[inferred] The lexer's core is rewritten into this fragment in S2, keeping
every golden. The rewrite also fixes the output contract (§3.3), which is
needed anyway for a fair benchmark.

## 4. Sequence, gates and cost

[inferred] Each stage lands only with an implementer and a date and runs
through LLP 0008's lanes; none adds a blocking check. Estimates are agent
time and are guesses.

| Stage | Work | Done when | Stop or narrow if | Estimate |
|---|---|---|---|---|
| S0, boundaries and bars | Fix §3.3's contract; adapt arm (a); write arm (b); profile the lexer's lexing into classification, serial state and output shares; measure `-O0` against `-O3` on the C emitter; the same profile and arms for UTF-8 validation against simdutf; register each showcase's bar | Both bars and all arms' numbers recorded before S1 | — (S0 informs, it does not gate) | One week |
| S1, the crux | Write the instruction semantics, in this repository's Lean development, of only the integer and NEON instructions the image may contain (importing LNSym's or Sail's definitions where they fit, which is a shortcut, not a prerequisite), with a conformance run on the benchmark's Apple core; in the fragment, write the scanning step S0 found hottest — classify, find the next boundary, advance the cursor, write compact output, including the tail and the padding contract — prove it against the byte-level specification, lower it, and prove the theorem of §3.1 for that function; then write a meaningfully different variant and time its re-proof | Both variants proved to the words, with proof size, agent effort, checking time and re-proof cost recorded | The first proof exceeds about three weeks of agent effort, or re-proof of a variant costs about as much as the first: keep a fixed set of proved primitives and let search vary only Laser-level composition; if even one primitive cannot be proved in the window, the vector claim is reported as not yet feasible and the scalar milestone remains | Two to three weeks |
| S2, the fragment | Design and pin the fragment of §3.2 and its Lean semantics; rewrite the lexer's core into it; check its IR into the repository as the specification | Every golden on the §3.3 projection, and the 28 tests equal under `laser verify` on the pinned semantics | The lexer cannot be expressed without allocation or closures: narrow the artifact to the scanning core and say so in the claim | One to two weeks, overlapping S1 |
| S3, the lowering and the theorem | Near-identity lowering of the fragment with rule proofs; register-allocation checker; encoder; Mach-O image writer; the whole-function composition proof; the theorem of §3.1 for the scalar lexer | **Scalar milestone**: the theorem holds for the whole lexer core on macOS, checked by Lean's kernel, with the audit's trusted base as §3.1 states | The composition proof exceeds the S1 cost model by more than 3×: try producer (a) of §3.4 on the same function and keep the cheaper | Four to six weeks |
| S4, the search | Agents vary Laser-level composition over proved primitives; superoptimized straight-line blocks; each accepted variant re-proved to the words; benchmark per variant | The lexer's ratio against arm (b) recorded at its best; the Rust port of the winning algorithm added to arm (b) | Two weeks with no accepted variant improving: report the best | Two to four weeks |
| S5, the result | Audit output, the theorem's statement, benchmark tables on held-out inputs, the ELF port on Linux Arm64, a write-up a reader outside the project can check | Published in the repository | — | One week |
| S6, the front end | Prove source-to-IR for the fragment (LLP 0002.000 L1′), or the round-trip printer it proposes, and remove the front end from the trusted base | The audit drops the front end for the fragment | — | Unknown until S2's fragment is fixed |
| Next showcases | UTF-8 validation (the speed headline: parity with simdutf plus the theorem), JSON against simdjson, then the decompressor; each reuses the fragment, lowering and instruction semantics, extending them where needed | Each against its own S0 bar | Each stops on its own bar; the ladder continues after success, per ccheever | Weeks each, shrinking with reuse |

[inferred] The scalar milestone of S3 is a result on its own terms: one
theorem from a product lexer's IR to the Arm64 words, with no compiler
trusted, produced by agents.

[inferred] The trade, named as the rules ask. S0 and S1 are measurement and
one proof inside the loop and displace nothing. S3 builds "a compiler
backend of our own" for a designed fragment; the change that starts S3
moves that line of [NOT-DOING](../rules/NOT-DOING.md) to "a general-purpose
backend", says what it unblocks (the showcases) and what it defers (the loop
lanes it takes, named then). It adds `validator/` (Lean) beside `semantics/`
and an async lane; no gate.


===== CONTEXT: LLP 0002.000 (accepted direction, Draft) — the verification chain =====
### 2.2 The chain

[inferred] The chain a claim about a running Laser program passes through,
and what each link is held to at the end state:

```
intent ──► specification ──► Laser source ──► front end ──► checked program ──► Pilot
                                                                 │                 ▲ refines
                                                                 ▼                 │
                                                        Lean semantics ◄── native IR ──► C / Rust ──► machine code ──► host
```

| Link | Claim at the end state | How it is established | What stays trusted |
|---|---|---|---|
| L0 specification | The contracts, invariants, tests and manifest say what the human meant | Independent review of statements (LLP 0002 B.4); the exploit check ([LLP 0006.009](0006.009-spec-strength-and-unobserved-surface.rfc.md)); the human projection | The human |
| L1 semantics | One Lean definition of every core construct: typing, evaluation, effects, capabilities, memory policies, traps; scheduling as it joins | It is the definition; its internal theorems (§4.1) guard it against being wrong in the ways a semantics can be | The definition itself, read by people |
| L1′ front end | The embedded program is the program the author wrote | Today: the Rust parser, resolver and Lean emitter, named as trusted. Stage 1b: a printer from the embedding back to canonical source, round-tripped per build against `laser fmt`'s output. Later, if measured worth it: embed the unresolved program and let the Lean checker resolve it | The parser and emitter until the round trip; the printer's equality check after |
| L2 checker | `check p = true → WellTyped p`, and well-typed programs satisfy the core theorems | The Lean checker proved sound; Rust `laser-sema` kept equal to it by differential testing over the corpus, generated programs and mutants; release builds certified by running the Lean checker | Lean's code generator, which compiles the checker to native code (as for every extracted Lean artifact) |
| L3 Pilot | What Pilot computes on the core, the semantics computes | Differential testing over every fixture and generated programs now; the evaluator core extracted (Charon/Aeneas) and proved to refine the semantics once it has stopped moving, as exact2 did for its VM | The extraction tools; the Rust standard functions they model |
| L4 native | What the native artifact computes, the semantics computes | A Lean model of the IR; a lowering from semantics to IR proved to preserve meaning; release builds lower with that Lean lowering; the loop's Rust lowering is held to it by trace-level differential testing; the C and Rust emitters named as trusted until proved | The emitters; the system C compiler or rustc, named with its version, until binary-level validation is reused (§4.4) |
| L5 runtime and library | Allocator, reference-counted cells, cycle collector, scheduler, channels, prelude implement the source memory model and meet their contracts | An acyclic plan (§4.5): a model of the low-level primitives; representation invariants proved against it; a theorem that the runtime implements the memory model the core theorems assume; the prelude's contracts `proved` | What is not yet proved, listed, starting with a small trusted runtime for the owned-value subset |
| L6 host and foreign | A capability adapter does what its environment contract says; an `extern` does what its manifest says | Contract tests (`tested`) beside the `trusted` label; never a proof | Every adapter and `extern`, per manifest entry |
| L7 checker of the checker | The proofs are proofs | Lean's kernel; `lake check` with an alternative kernel on the async lane when the FRO ships it ([LLP 0003.047 §1](0003.047-verification-infrastructure.research.md#1-the-lean-ecosystem-in-october-2026)) | Lean's kernel and the alternative; the machine they run on |

[inferred] "Fully" is then a measurable statement rather than a slogan:
**every link from L1 to L5 is proved for the constructs a build uses, and the
trusted base of a build is the enumerated remainder, printed by `laser audit`
in lines**: the semantics definitions, the theorem statements the build
relies on with their assumptions, the front end until the round trip covers
it, Lean's code generator, the extraction tools' pinned revisions, the
emitters and the system compiler's version, each host adapter and `extern`
with its manifest entry, each `unsafe` block with its invariant, and each
item the theorems do not yet cover with the construct that excludes it. A
reviewer who wants to know what they would have to read to trust a Laser
binary reads that list. Theorem's list for a C binary has three entries and
one of them is "the hardware"; Laser's will be longer at the bottom (the
system compiler) and far shorter in the middle (no "the program is what the
fuzz targets exercised"). The finish line for this document is that list
existing, being true, and shrinking on a published curve. A build is
*successful* when it checks and tests; it is *certified* when the async lane
has run the Lean checker and the validations on exactly that program, those
artifacts and those dependency revisions; the audit never conflates the two.

[inferred] What "fully" does not mean. It does not mean the hardware, the
operating system, the C compiler or rustc are verified by this project; it
means they are named, and that binary-level validation of a Laser-built
artifact against a machine model is reused from the people building those
models (Theorem's RISC-V and Linux process semantics in Rocq; AWS's LNSym for
Arm in Lean; Sail's models) rather than built here. It does not mean every
program is proved correct; it means every program has the core theorems for
the items in the core and its contracts are proved or honestly labelled. It
does not mean the specification is right. "'Formally verified' does not mean
'bug-free'" is in the Anthropic post for a reason, and L0 is where Laser's
bugs will live.
