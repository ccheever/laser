# S3: frozen FragmentV1 lexer to Arm64 words

[inferred] Draft design by Codex, lane sc-s3design, 2026-10-24 Pacific; no backend or lexer theorem
implemented here. Scope: [LLP 0002.003 §§3.1–3.5, 4, 11.3, 11.6](../llp/0002.003-validated-native-backend.rfc.md).

[inferred] Choices below are this lane's or the orchestrator's proposals, not human ratification.
[observed] Foundation is empty; LLP 0000/0002.003 are Draft/current. The [scope
extension](../rules/NOT-DOING.md#scope-change--the-verified-fragment-lowering-2026-10-24) allows only
this backend; [FRAGMENT.md](FRAGMENT.md) §§2–4 and the [relation](../validator/Validator/Showcase/FragmentV1Relation.lean)
pin its operational/observation boundary. [inferred] No new gate.

## 1. The theorem and prerequisite pin repairs

[observed] `Refines` currently conjoins ProgramContract with universal refinement from InputContract
and MachineEntry alone ([relation](../validator/Validator/Showcase/FragmentV1Relation.lean):313–316).
Its pointwise conclusion, which S3 retains verbatim, is:

```lean
def RefinesAt (p : Program) (machine : MachineModel σ) (a : EntryInput)
    (ir : Config) (initial : σ) : Prop :=
  a.imageBytes = 4 * machine.words.length ∧ machine.imagePlaced machine.words a initial ∧
  ∃ irFuel machineFuel irResult machineResult observation,
    run p irFuel ir = irResult ∧ observeResult a irResult = some observation ∧
    machine.run machineFuel initial = some machineResult ∧ machine.normalReturn machineResult ∧
    machine.observation a machineResult = some observation ∧
    AccessSafe p a irFuel ir ∧ ImmutablePreserved p a ir.state.mem irResult.config.state.mem ∧
    machine.dataSafe a machineFuel initial ∧ machine.fetchedPCsValid machineFuel initial ∧
    machine.externalReturnOnlyAtCompletion machineFuel initial ∧
    machine.spConstant machineFuel initial ∧ machine.linkRestored initial machineResult ∧
    machine.immutablePreserved a initial machineResult
```

[observed] **The outer quantifier is defective for a real image.** InputContract does not fix image
extent; MachineEntry fixes neither PC, instruction words nor x30. Yet entryCoverage admits every
InputContract, forcing every admitted extent to equal one fixed word-list length (relation:164–172,
266–290, 300). The round-1 temporary kernel lemma derived that consequence; this is an interface
defect, not an IR guard obligation.

[inferred] (orchestrator) A re-pins the relation and a new reviewed relation-layer file
`Validator/Showcase/FragmentV1Machine.lean`. Its concrete model constructor takes **only words,
entry offset, code bitmap and pool offsets**; entry/region/safety definitions are fixed by the pin,
not client predicates. Instrumented state contains actual Arm64.State, initialized-byte bits and an
entry snapshot. `run` uses Arm64.step plus ghost updates, never the IR interpreter; prove
`(run k initial).map (·.machine) = Arm64.run k initial.machine`. Stores initialize exactly written
bytes. Canonical entry lifting snapshots the actual raw state and sets initialized exactly to
`entryInitialized lexerS3 a`, false on every writable byte; callers never preinitialize private homes.

[inferred] ArtifactEntry is a concrete predicate over that raw state/lift: exact extent and canonical
pool offsets; `Placed` asserting `mem.readLE (imageBase+4*j) 4 = words[j]` for **every word**, including
code, pool and padding; aligned, nonwrapping image; PC at root entry; aligned entry x30 outside the
entire image; mapped, disjoint, aligned 25,904-byte private-frame footprint; canonical ghost snapshot.
It is an outer hypothesis of repaired Refines. Keep RefinesAt's entire conclusion and entryCoverage.

[inferred] imagePlaced is Placed; normalReturn checks saved entry x30. Safety fields use Arm64.run prefixes/accesses, following
[LegalRun](../validator/Validator/Lower/Prefixes.lean):62 and
[runTrace](../validator/Validator/Lower/AccessTrace.lean):24–49: every fetched PC is aligned and in
the code bitmap, never pool/padding; the first external return is the final step; SP is constant
at every prefix; x30 equals the saved raw entry value on return. Every data byte satisfies region
permissions/nonwrap and initialized-read checks, including spills. Immutable source/image/pool
bytes stay fixed. Shared observeChecked reads actual memory and x0/x1/x2; hidden storage stays hidden.

[observed] FRAGMENT.md §2 anticipates the frame parameter; frozen `ir/Program.lean`:34 sets it to 0
and no function names `$frames`. `Program.validate` reads entry only through entry.function
([check](../validator/Validator/Showcase/FragmentV1Check.lean):179–201); step/run and their callees
do not read entry ([exec](../validator/Validator/Showcase/FragmentV1Exec.lean):191–306).
[inferred] A owns `Showcase/LexerS3.lean`: exact frozen Program with only frameBytes := 25904,
alignment 8. Prove unchanged functions/layouts/constants/other entry fields, validate/step/run
equalities and entry transport hiding the unused frame descriptor. Transport ProgramContract from
frozen ZContract; do not repeat its ~182 s evaluation. Transport **Hoare predicates**, AccessSafe,
ImmutablePreserved and observations with the disjoint extra region, so C's summaries apply to lexerS3.
The frozen Program.lean:28 relationHash becomes stale after re-pin; the image manifest is
authoritative for frozen hashes, adaptation and new relation/machine hashes. Do not rewrite bodies.

[inferred] Proposed headline APIs (not existing theorems); the model is a named concrete definition:

```lean
def lexerMachine := FragmentV1Machine.model lexerImage.words lexerImage.entryOffset
  lexerImage.codeBitmap lexerImage.poolOffsets
theorem lexer_encoded_refines
    (hc : InputContract lexerS3 a m)
    (he : MachineEntry lexerS3 lexerMachine.mem lexerMachine.initialized lexerMachine.reg a m initial)
    (ha : ArtifactEntry lexerImage a initial) :
    ∃ ir, entryStart lexerS3 a m = .ok ir ∧
      RefinesAt lexerS3 lexerMachine a ir initial
```

[inferred] The kernel-checked headline package conjoins positive ProgramContract, frozen-program/
Hoare transport, **universal combined coverage**, and this refinement plus §5's ABI side theorem.
Coverage: for every contract-valid source/padding, capacity and arbitrary initial writable storage
(outputs and scratch included), there exist `a m initial` representing those same contents with
`InputContract ∧ MachineEntry ∧ ArtifactEntry`, with **no execution hypothesis**. Canonical placement
overlays all image words in disjoint memory without changing caller bytes; for already placed valid
caller regions, prove combined coverage after that overlay too. The relation pin defines caller
validity from the existing byte/capacity/alignment/nonwrap/disjointness clauses, with no new lexical
restriction. Also prove existence for **every n ≤ maxInput**, and every valid UTF-8 content of length n,
including n=0; a single witness is insufficient. Include coverage in the package's axiom report.

[inferred] Publish a corollary directly on **Arm64.run** from arbitrary raw contractual entries:
`∃ k u, Arm64.run k s = some u ∧ u.pc = s.x 30 ∧ ...`, with matching observation, access/fetch/return
safety, SP/x30/ABI preservation and immutable bytes, as Utf8Theorem:16–22 does. It uses the canonical
ghost lift, not an additional caller-supplied StateRel hypothesis. All headline/package/projection/
coverage/ABI `#print axioms` reports are subsets of propext, Classical.choice, Quot.sound.

## 2. Measurements of the frozen constructor tree

[observed] `python3 showcase/lexer/fragment/measure_lowering.py` compiles 21 modules through Program
(not ZContract), traversing actual constructors. Its [Lean measurement](lexer/fragment/measure_lowering.lean)
computes backward may-liveness after guard/annotation erasure, loop fixed points and nearest exits.
Call-live is the union across calls, including borrowed inout cells, not peak pressure; descriptors are separate.

[observed] Width columns count bool/u8/u32/u64; u16 and lane128 counts are zero everywhere. Signed
locals are included in u64's width count (emit 1, number_overflows 39, lex_spans 2). Loops/depth count the lowered
range loops too, and exclude callee loops.

| Function | Locals | bool/8/32/64 | Call sites | Loops/depth | Call-live |
|---|---:|---|---:|---|---:|
| trimmed_end | 126 | 40/54/0/32 | 0 | 1/1 | 0 |
| space | 7 | 2/5/0/0 | 0 | 0/0 | 0 |
| at | 6 | 0/2/0/4 | 0 | 0/0 | 0 |
| letter | 15 | 6/9/0/0 | 0 | 0/0 | 0 |
| digit | 7 | 2/5/0/0 | 0 | 0/0 | 0 |
| declaration | 296 | 80/103/0/113 | 0 | 1/1 | 0 |
| emit | 40 | 3/0/17/20 | 0 | 0/0 | 0 |
| word | 29 | 12/17/0/0 | 0 | 0/0 | 0 |
| ident_end | 68 | 24/31/0/13 | 1 | 1/1 | 2 |
| vendor_end | 259 | 60/88/0/111 | 3 | 1/1 | 4 |
| threshold_digit | 2 | 0/1/0/1 | 0 | 0/0 | 0 |
| number_overflows | 131 | 15/36/0/80 | 2 | 3/1 | 8 |
| frame | 10 | 0/0/5/5 | 0 | 0/0 | 0 |
| template_end | 112 | 4/26/16/66 | 4 | 2/2 | 5 |
| hex | 24 | 10/14/0/0 | 0 | 0/0 | 0 |
| punct | 32 | 6/25/1/0 | 0 | 0/0 | 0 |
| scan_line | 455 | 115/156/23/161 | 9 | 6/2 | 12 |
| lex_spans | 375 | 43/18/64/250 | 10 | 10/2 | 24 |
| **Total** | **1994** | **422/590/126/856** | **29** | **25/max 2** | — |

[observed] Index counts below separate explicit guards / access checks attached to
load/store/checkAccess. These are separate dynamic obligations even when they repeat a source site.
C is failing conversion guards: zero throughout; there are eight executable inRange predicates
instead (six emit, two scan_line), implementing four Option conversions. They must retain their
Boolean meaning. LC counts written invariant/rank-safety/iteration clauses and explicit invariant
statements; R counts rank expressions, each requiring nonnegative admitted values and strict
decrease at consecutive admitted iterations.

| Function | Index explicit/access | Overflow | C | Unwrap | Assert | LC/R |
|---|---|---:|---:|---:|---:|---|
| trimmed_end | 4/4 | 9 | 0 | 0 | 0 | 3/1 |
| space, letter, digit, word, hex, punct | 0/0 each | 0 | 0 | 0 | 0 | 0/0 |
| at | 1/1 | 0 | 0 | 0 | 0 | 0/0 |
| declaration | 31/31 | 31 | 0 | 0 | 0 | 3/1 |
| emit | 4/8 | 4 | 0 | 3 | 0 | 0/0 |
| ident_end | 2/2 | 2 | 0 | 0 | 0 | 3/1 |
| vendor_end | 24/24 | 29 | 0 | 0 | 0 | 3/1 |
| threshold_digit | 0/1 | 0 | 0 | 0 | 0 | 0/0 |
| number_overflows | 7/7 | 15 | 0 | 0 | 0 | 9/3 |
| frame | 4/8 | 0 | 0 | 0 | 0 | 0/0 |
| template_end | 6/8 | 22 | 0 | 0 | 0 | 8/2 |
| scan_line | 15/15 | 28 | 0 | 2 | 0 | 18/6 |
| lex_spans | 34/56 | 38 | 0 | 0 | 5 | 20/10 |
| **Total** | **132/165** | **178** | **0** | **5** | **5** | **67/25** |

[observed] Executed graph traversal finds no cycle; deepest path has five functions: lex_spans →
scan_line → vendor_end → ident_end → at. The complete nonempty adjacency list, preserving call
multiplicities, is:

```text
lex_spans       → trimmed_end, at, declaration, emit×6, scan_line
scan_line       → at×3, vendor_end, ident_end, number_overflows, template_end, punct, emit
vendor_end      → at×2, ident_end
ident_end       → at
number_overflows→ threshold_digit×2
template_end    → frame×3, at
```

[observed] The five predicate declarations still exist in Program, although root-reachable uses were
expanded. Emit/prove their simple bodies too; no reachable helper or number/refusal path may be
excluded from the root theorem.

## 3. Architecture and cost decision

[inferred] Choose a generic, fallible Lean compiler and a once-for-all forward simulation of
**normally completed** FragmentV1 executions. Keep structured control, static function frames, and
one location per local. This accepts the orchestrator's generic-simulation hypothesis but rejects
its expectation that whole-function locals mostly fit registers: 1,994 names include many
temporaries. Compile all 18 declarations, with no profile-based exclusion. The generic theorem is
reusable across accepted programs, not a total compiler for every FragmentV1 constructor: initial
executable lane/div/rem/safe forms may return unsupported.

```lean
compile : FragmentV1.Program → Except CompileError Image
compile_with : Program → AllocationCandidate → Except CompileError Image
lexer_compiles : compile lexerS3 = .ok lexerImage -- prove by kernel evaluation
compile_simulates : compile_with p allocation = .ok img →
  StateRel p img a ir body → -- includes placed image and canonical saved-entry context
  run p irFuel ir = result → observeResult a result = some o →
  AccessSafe p a irFuel ir →
  -- exists a finite encoded-word run, same o, all RefinesAt machine conjuncts
  MachineCompletion img a body o
```

[inferred] The public theorem composes §5's encoded ingress with this body simulation; callers
supply MachineEntry/ArtifactEntry, never StateRel or initialized private locations.

[inferred] Image includes words, code-offset bitmap, function/node boundaries, frame manifest, entry
offset, pool placements, decoded intentions and checked allocation. compile rejects invalid
programs, cycles, source access/forwarding of the private frame buffer, unsupported executable
operations/types, insufficient declared frame bytes, excess depth, bad offsets/encodings. Guards, facts and annotations
emit zero words; normal IR execution supplies their truth. Runtime predicates used by
assignments/branches are not erased. No runtime trap ABI is needed. The compiler theorem is
conditional; the lexer theorem must independently establish normal completion on **all**
contract-valid inputs.

[inferred] Prove expression/location/structured continuation simulation once, using structural-path
labels and CodeBoundary-style normal/return/break/continue exits. Relate active cells/descriptors
and callers to homes/registers/saved links; public memory agrees outside private frames. Induct on
finite IR execution (zero steps for annotations), DAG-induct calls. Derive fetch/access from placement
and store frames, never per-block caller hypotheses.

[observed] S1 §11.3: first step 1,711 program-specific word lines/71 lane minutes including the layer;
second 1,484/19. UTF-8 §11.6: 1,585/37 plus 776 reusable lines. Existing Lower/FragmentV1Lemmas are
ingredients, not this compiler theorem. [inferred] Nine nontrivial functions at 19–37 minutes suggest
171–333 minutes before new call/alias issues, excluding tiny predicates. Generic simulation pays
once; S4 changes IR summaries and compile equality. Spills require neither full-memory nor instruction-count
equality. This is a cost hypothesis, not a measurement.

[inferred] (orchestrator) Record compiler/simulation, IR obligations, word instantiation and packaging
separately, plus an inclusive total. At **213 agent-minutes** of generic word composition (3×71;
A's simulation plus B, and D's word instantiation; exclude IR safety/packaging), **pause and reassess**;
this is mandatory even though the estimates can reach it. Also flag >5,133 image-specific proof
lines (3×1,711). The fallback proof route is **S1-style per-function composition on our compiler's
own words**. Compare a completed slice containing calls and the same observation/ABI/safety claim,
under a bounded 71-minute feasibility trial; record sunk costs and keep the cheaper demonstrated
route. This deviates from LLP §4's S3 row wording (try producer (a)); it is [inferred] (orchestrator),
open to veto. Clang -O3 remains benchmark arm (c): it lacks the structural correspondence assumed
by either present proof layer. Changing proof route cannot remove IR safety/termination obligations
or license a narrower scanning-only headline.

## 4. Lowering recipes and required forms

[inferred] These are recipes, not permission to use assembler aliases without checking their
underlying encoding. Scalar representations zero-extend narrow bitvectors; signed
comparisons/arithmetic explicitly sign-extend operands.

| IR construct | Lowering / Arm64 forms |
|---|---|
| local/literal/len; assign | Checked location read; MOVZ/MOVK constants; descriptor length slot; location write. MOV is ORR with ZR. |
| add/sub/neg/mul | ADD/SUB or SUB from ZR; MUL as MADD with ZR. Truncate w8/w16 using UBFM; W writes handle w32. |
| bit and/or/xor/not | AND/ORR/EOR/ORN, then width normalization. Source size/i53 adjustments already printed in IR remain ordinary operations. |
| shl/shr | UBFM/SBFM for literals or LSLV/LSRV/ASRV; normal IR run proves count < operand width. |
| eq/ne/lt/le/gt/ge; boolNot | SUBS to ZR then CSINC/CSET or B.cond; unsigned LO/LS/HI/HS vs signed LT/LE/GT/GE; bools are 0/1. |
| andThen/orElse; inRange | Branching expression recipes preserve short circuit; inRange compares mathematical bounds, clipping bounds outside the operand domain at compile time. |
| cast; clz/ctz | UBFM/SBFM for source-signed extension/truncation; CLZ, or RBIT+CLZ on the semantics' extended 64-bit operand, including zero → 64. |
| div/rem; executable safe | Initial compiler returns unsupported; neither occurs in executable lexer expressions. Annotation safe expressions are erased. |
| load/store/checkAccess | Address = base + index*stride + field offset using ADD/LSL/MADD; LDRB/H/W/X and STRB/H/W/X. Bool load normalizes any nonzero byte; store writes 0/1. checkAccess emits nothing. |
| guards/facts/invariant/LoopAnn | Zero words; consume corresponding successful IR transitions in simulation. No invariant is treated as an axiom. |
| seq/skip/ite | Concatenate; empty; prep then CBZ/CBNZ or CMP+B.cond and a join B. Ordered match is already nested ite. |
| while/break/continue | Header prep, test, body, back B; nearest exits target after-loop/header respectively. Preserve printed range increment before continue. |
| call/ret | Prepare callee static slots left to right, save caller allocations, BL, restore then copy results; save/restore x30, RET. Inout forwards addresses. |
| loadLane/storeLane/lane ops | Extension seam: Q load/store, DUP/MOVI, CMEQ/CMHI/CMHS, vector logic/TBL/SHRN/UMOV/USHR/EXT/INS. Initial scalar image rejects these explicitly. |

[observed] `Arm64.Decode.forms` and [conformance](../validator/conformance/RECORD.md) cover BL/RET,
ADR, scalar memory, MADD, bitfields, variable shifts and selects. **Missing scalar forms: none.**
Potential later division additions: UDIV/SDIV Wd,Wn,Wm and Xd,Xn,Xm; remainder uses existing MSUB.
[inferred] Those are not S3 requirements; additions need decoder/semantics tests and fresh Studio A
conformance. Emit no BLR, pointer-auth, BTI, stack probe, syscall or compiler-generated image helper.

## 5. Frames, registers, and the checker

[inferred] x6 is the immutable frame-arena base; SP never participates in an address or destination.
x18 and x29 are untouched. Allocate from x9–x15 and x19–x28 (17 registers); x0–x5, x7–x8, x16–x17
are expression/address scratch. Prefer non-`$` locals, in declaration order, then generated names.
Force all address-taken roots and inout formals out of registers. The first allocator does no
splitting or sharing; its candidate is untrusted.

[inferred] A proves an **ingress/prologue rule** from MachineEntry ∧ ArtifactEntry to StateRel through
the actual encoded prefix. Before any scratch-register use, copy x0–x6 to root value/descriptor
homes (reserve an ingress slot within existing evaluation temporaries for x6); eight-byte stores
fit directly. Canonical lifting constructs the ghost entry snapshot from the raw state. The prefix
saves host x19–x28/x30, derives levels/saved descriptors and lengths, and initializes root locations;
every store updates ghost initialization. No caller-prepared homes/register allocations are assumed.

[inferred] Every local has a distinct eight-byte canonical home, even if allocated a register. An
inout formal's home contains the borrowed cell's address: its reads/writes dereference it;
forwarding passes that address, not the pointer-slot address. A caller cell passed by inout must
have a stable home. No copy-in/out representation is used. Root bundles preserve field order. Each
explicit buffer parameter has two eight-byte base/length slots; permission, layout and region
identity are checked static/ghost metadata. Constants use PC-relative ADR into the pool, not an
extra implicit mutable descriptor.

[inferred] Reserve 64 eight-byte evaluation temporaries per function; reject executable expression
nesting beyond 64 (measured maximum: 4). Reserve result slots and one saved LR. For L locals, B buffer parameters, R
results, frame size is `align16(8*L + 16*B + 8*R + 8 + 512)`. Frames follow frozen functions-list
order after an 80-byte host-save header. The measured formula gives **25,904 bytes**, alignment 8,
in addition to 185,376 bytes of levels/saved scratch: **211,280 bytes** if coallocated, with
disjoint partitions. Publish offsets and assert the compiler manifest equals them by kernel
evaluation. [observed] Decode.lean:28–39 gives scaled-immediate maxima 4095/8190/16380/32760 bytes
for byte/half/word/doubleword; unscaled STURB is rejected. [inferred] Eight-byte slots fit, but
narrow accesses need a checked recipe: use a direct scaled offset only if aligned/in range;
otherwise MOVZ/MOVK the offset into address scratch, ADD x6, then load/store at offset 0. Keep
eight-byte canonical homes and the measured layout; grouping by width is an optional later layout
change requiring new checked offsets, not needed for correctness. Buffer accesses compute addresses.

[inferred] Before a call spill every allocated caller register to its home; after return reload
them **and reload buffer base/length slots before use**, then assign results. This avoids trusting liveness even for
previously undefined locals (their hidden homes may receive arbitrary bits). Callee
arguments/results lie in its own disjoint frame. An acyclic graph means a function can never be
active twice, even at different call sites; siblings reuse their own frames sequentially. Every
callee saves its incoming BL link once in its own LR slot before another BL; call-site saves never
overwrite that slot with a nested call's fallthrough address. Root saves entry x30 there and
x19–x28 in the header; restore them at external return. Prove a side theorem **ABIFrame**: at that
return x18 and x19–x29 equal entry values, and all 128 bits of v8–v15 are unchanged, alongside SP/x30.
Use static no-write predicates for x18/x29/SP/vectors and a save/restore proof for x19–x28.
The host adapter handles the private x0/x1/x2 result bundle outside the proved core.

[inferred] The executable allocation/layout checker establishes local-name/type coverage, register
injectivity per function; no destination x6/x18/x29/SP, including implicit writebacks; entry-prefix
coverage; home/frame/temp/result bounds/nonoverlap; typed inout pointers to stable **ancestor homes**
whose values StateRel relates by **dereferencing**, including forwarded borrows; argument modes/layouts;
complete saves/reloads and LR ownership. Check frame overlap for every pair simultaneously active
on a **root-to-leaf path**, not merely caller/callee edges (the initial layout is globally disjoint).
Prove checker soundness once. Local spelling never establishes alias identity. Bad candidates error.

## 6. IR obligations and function contracts

[inferred] Build Hoare rules over step/Steps/run/AccessSafe and initialized bytes, with all four exits.
Reuse FragmentV1Lemmas' fuel_monotone/call_composition/nearest-loop/nested_loop_rule; add invariant
establishment and well-founded ranks. Prove observeResult succeeds, immutables stay fixed and every
prefix access is safe. Derive finite fuel by well-founded induction plus administrative/call steps;
no new interpreter or shared IR/machine fuel bound.

| Guard kind | Required discharge facts [inferred] |
|---|---|
| Index/access | Local test for at/pool/prefix lookahead; cursor/endpoint loop invariants for scans; entry capacities/nonwrap; cross-function initialized token, level, saved and template-frame prefixes. |
| Overflow | Local branch inequalities; rank-safe cursor increments/subtractions; n ≤ 16,777,214 and capacity < 2^53; signed number-counter/exponent bounds propagated through calls. |
| Malformed outcomes | Definite assignment before local reads (Eval:44–46); descriptor length < 2^64 (:176–179); shift count < operand width (:99–103). Discharge `.safe` shift guards in F0006/F0017P0000 before totalizing the operation: Arm64 variable shifts mask counts (Exec:14–16). Static validation discharges structural/type failures. |
| Conversion | Eight executable range predicates retain code. Entry/loop bounds prove four conversion Options are Some when unwrapped; they are not extra assumptions. |
| Unwrap | Three emit u32 conversions and scan_line's column conversion from span bounds; template Option is Some on the preceding is_none=false path. |
| Assert | Five root asserts follow entry descriptors/capacities/constants exactly. UTF-8 validity supplies no capacity or initialization fact. |
| Loop clause | Prove entry and all required exit invariants, rank arithmetic/nonnegativity after true condition preparation, and independent decrease for each admitted back edge. Handle break/continue and return at their actual interpreter timing. |

[inferred] Prove contracts in DAG order: termination, no guard/annotation/malformed failure, writable
footprint and initialized reads, over exact frozen definitions. State them for lexerS3 (frameBytes
25904), or apply A's proved Hoare-predicate transport. At **each call site**, the callee precondition
must follow as a caller postcondition there, not as a new root assumption; compose path-local facts.

| Functions | Contract needed by callers |
|---|---|
| space/letter/digit/word/hex/punct | Total scalar predicates/code lookup, no accesses. |
| at | Total for every size index; returns byte only when i < length, else 0. |
| threshold_digit | Total for every size index; numeric pool bytes in 0..9, default 0, ASCII +48; read-only pool agreement proves its fact. |
| trimmed_end | begin ≤ result ≤ finish ≤ n; backwards cursor never underflows, including multibyte whitespace tests. |
| declaration | start ≤ limit ≤ n; counted length justifies each fixed keyword offset. |
| ident_end/vendor_end | start ≤ result ≤ limit ≤ n; vendor failure returns start; successful scan advances; +1 lookahead uses at and bounded arithmetic. |
| frame | Given at < capacity, initializes all four fields of exactly one scratch record; existing initialized prefix preserved. |
| template_end | start < limit ≤ n, sufficient token-tail space; returns None or Some end in (start,limit]; every pushed frame initialized, positive frames before top reads, frame/depth bounds; escaped cursor may reach limit+1. |
| number_overflows | A syntactically scanned numeric slice, not arbitrary bytes; mantissa counters ≤ slice length, exponent accumulator ≤ 655359, comparison ∈ {-1,0,1}; threshold loop bounded by 309. No float-correctness reproving is required for refinement of this frozen computation. |
| emit | If nref=0, one free token slot and bounded span/line/column; appends initialized record and count. After refusal it writes nothing. |
| scan_line | Prove numeric-slice syntax before number_overflows; span bounds/free token credit and initialized state before emit; disjoint token tail/capacity/initialized frame prefixes before template_end/frame. Preserve credits and initialized prefixes on every return, plus cursor progress, bounded depth/seen/error column and refusal recovery resources. |
| lex_spans | Supply scan_line/emit's site-local credits and initialized state; initialize levels, snapshot/restore initialized prefixes; counts/selected prefixes satisfy observeChecked, including empty input and stop at 20. |

[inferred] The root's hard invariants are resource accounting, not lexical classification: token
credits from disjoint consumed bytes and indentation pushes, newline/dedent debts and eof reserve
proving `2*n+1`; template scratch tail disjoint from committed tokens; strictly increasing live
indentation levels and their historical byte charges proving at most 5792 non-root levels
(`5793*5794/2 = 16,782,321 > maxInput`); recovery restores a previously charged stack;
line/column/depth fit machine widths. Once nref>0, emit suppression and root's final ntok=0 matter,
but template scratch still needs a capacity proof. The written loop clauses are generally too weak
alone: strengthen proof-side invariants with initialized prefixes and credits, without editing the
frozen IR.

## 7. Encoder, Mach-O writer, words check, and audit

[inferred] Use a total Lean encoder returning Except, with a theorem `checkedEncode i = .ok w →
Arm64.decode w = some i`. Extend/reuse the round-trip pattern in Lower/Utf8Encode, not its unchecked
field truncations. Resolve symbolic labels in a two-pass fixed-size layout; reject signed
displacement/range/alignment failures. Root code starts at image offset zero; other functions follow
deterministic order. Append the 309-byte threshold pool, zero-pad to a word, and include all
pool/padding words in words. Only code-bitmap offsets are fetchable. Prove pool placement and fetch
framing.

[inferred] Write the object in a small zero-dependency standalone Rust crate `showcase/lexer/arm-d/`
with an empty `[workspace]`. It consumes an image manifest exported by Lean; it is an untrusted
serializer, not another compiler. Emit a little-endian ARM64 MH_OBJECT with
LC_SEGMENT_64/section_64, LC_SYMTAB/nlist_64, one contiguous `__TEXT,__text` image containing code
and pool, start/end symbols, and no relocations within it. Do not flag the mixed section as pure
instructions. Source of field layouts: the installed macOS SDK's `mach-o/loader.h` and
`mach-o/nlist.h`; inspect the first object with system tools as extra evidence.

[inferred] **Mandatory:** prove `lexerImage.words = [literal]` by kernel decide, as S1 did; export the
literal separately from the writer's manifest. An independent bounds-checked Mach-O reader finds
the final symbols/section and compares **every byte of the linked extent**, including pool/padding,
against LE serialization of that kernel-checked literal. Require size, entry/constant offsets and
no in-image relocation/fixup records. Clang/ld link outside the theorem. Before timing, compare the
**same full extent in loaded memory at the exact address then called**; an entry-word check is
insufficient. Bind audit/benchmark to that executable/digest. Hashes identify artifacts; full equality
is the check. Kernel checking a literal does not authenticate a file read or the loaded-memory check.

[inferred] `laser audit`'s conceptual trusted base remains LLP §3.1's: kernel; pinned Arm64
semantics plus Studio A conformance (including unaligned Normal memory behavior); FragmentV1
semantics/repaired statement and frozen/adapted IR; entry contract/layout/padding; source→IR front
end until S6; loader. The delta is the explicit relation re-pin, private frame size and
concrete machine/ghost/safety definitions in the new reviewed relation-layer file. List the raw
Arm64.run corollary, universal coverage/transport and **ABIFrame preservation theorem** in the audit,
with axiom reports and mandatory literal equality. The compiler, allocator, encoder, writer, C compiler,
assembler and linker gain no trusted status. The file/memory comparison is deployment evidence
linking the theorem artifact to the timed process; it does not prove the OS, harness or benchmark
correct.

## 8. S4, likely speed, and ranked risks

[observed] LLP §11.2: C -O0/-O3 gap 26.0–36.9×; minimum parity with (c), 1.89×/2.29× (b), plus
step/state bars; stretch 1.25× (b). [inferred] Expect the first spilled scalar image several times
slower than (b), unlikely to meet the speed minimum; report the actual ratio, S3's bar is the theorem.
Next: prioritize loop counters, select immediates/addresses, branch on comparisons; register sharing
needs checked interference beyond injectivity. Copy/constant elimination needs proved rewrites.

[inferred] S4 reuses compile_simulates/kernel compile evaluation; re-prove changed summaries/callers.
Lanes extend slots/encoder/simulation with vector lemmas. S1's step needs a FragmentV1-to-Spec.step
bridge, register/ABI adapter, relocated fetch, token credits and full-load/padding preconditions;
its embedding differs from ident_end. Vendor/refusal paths need dispatch facts. Superoptimized
blocks need kernel equivalence lifted through the same state/footprint relation, not SMT success strings.

[inferred] Ranked risks: (1) repair relation/zero-frame pins first; (2) resource invariants may expose
valid-input counterexamples requiring S2 fixes/re-freeze, not stronger caller assumptions; (3) generic
call/alias simulation may hit the stop; (4) slow kernel compile equalities: split certificates, retain
one root theorem, transport the contract; (5) speed needs S4; (6) linker/loader checks need the full image.

## 9. Five implementation lanes

[inferred] Estimates are agent-hours, not promised elapsed time. Dependencies refer to checked
interfaces, not waiting for every theorem in the upstream lane. One coordinator owns final
integration; file ownership below is disjoint.

| Lane / owned paths | Work, dependency and done-when | Estimate |
|---|---|---|
| A: `validator/Validator/Lower/FragmentV1/`, `Showcase/FragmentV1Relation.lean`, new `Showcase/{FragmentV1Machine,FragmentV1Hoare,LexerS3}.lean` | First freeze concrete machine/entry, Image/StateRel/Hoare signatures, lexerS3, ProgramContract/entry/run/Hoare transports, and checker/encoder guarantee Props for B. Publish LexerS3 separately immediately. Prove projection, universal combined coverage, encoded ingress, construct/call/loop simulation and compile_simulates parameterized by those guarantees. Done: generic theorem and standard axiom reports. | 2–3.5 h word work; 1–2 h interfaces/Hoare |
| B: `validator/Validator/Lower/FragmentV1Alloc/`, `.../FragmentV1Encode/` | After A's data types: executable plan, checked mapping, encoder and placement. Done: soundness/round trips, all 18 functions compile by kernel evaluation, exact 25,904-byte manifest, no new instruction forms. | 1.5–2.5 h |
| C: `validator/Validator/Showcase/LexerLeaf/` | After A's Hoare signatures: all 16 helpers, including numbers/template and resource-parameterized emit. Done: universal summaries over exact frozen definitions applying to lexerS3 directly or by A's Hoare transport; no golden assumptions. | 3–6 h |
| D: `validator/Validator/Showcase/LexerCore/`, new `Validator/S3.lean` | Start credit/initialized-state lemmas with A; consume C's summaries and A's transports. Prove scan_line/root totality/safety and every call-site precondition; instantiate word theorem and ABI side theorem. Done: full kernel package and raw Arm64.run corollary, axiom report, only entry hypotheses. | 4–8 h |
| E: `showcase/lexer/arm-d/` | Start with A's schema, consume B's export. Own writer, independent extractor, **own harness adapter in arm-d/**, full loaded-image check, test/dev equality and local unofficial ratio runner. May add only a new arm-d-specific common file, `showcase/lexer/common/src/arm_d.rs`. Done: linked/loaded full extent equals kernel literal, all projected goldens equal. Orchestrator owns shared harness/bench integration and official Studio A run. | 1–2 h |

[inferred] Freeze A's interfaces/adaptation first (target 20–30 minutes); B/C/D/E then proceed
concurrently. A's simulation takes checker/encoder guarantees as **Props B proves**; it does not
import B's implementation. B can compile lexerS3 before D's root proof. Coordinator owns remaining
root imports/CLI, shared harness/bench edits, laser audit and async import-order builds with isolated
LEAN_PATH; no duplicate authoritative terms. Log word agent-minutes across A/B/D for §3's mandatory
pause. S3 cannot finish without C/D's universal IR proof, even if native comparisons pass.

## 10. Exclusions and this design lane's evidence

[inferred] No implementation, general optimizer/backend, other ISA/ELF, source→IR/float/lane bridge
proof, semantic redesign, new gate or remote execution here. S4 and official Studio A measurements
remain later work; this document delivers neither image nor theorem. Pin repairs are prerequisites.

[observed] Round-1 UTC (`date -u`): start `2026-10-25T02:50:01Z`; measurements `2026-10-25T02:58:37Z`;
draft `2026-10-25T03:03:23Z`; end `2026-10-25T03:13:07Z`.

[observed] Round 1: 18 functions measured, 57 forms decoded/covered, entry-gap lemma kernel checked; npm check passed (22/22, 127 docs, 755 refs).
[observed] Round 2 start `2026-10-25T03:33:49Z`; rerun: 18 functions/1,994 locals/29 calls/25,904 frame bytes.
Temporary Lean probes: 3 transport lemmas, 10 decoder/shift checks, validate/step/run dependency audits passed.
`npm run check`: 22/22; 127 docs/755 refs, zero errors. End UTC is in the handoff; only this tracked document changes.

## 11. Review disposition

[inferred] (orchestrator) Dispositions below cover all findings in `s3design-1.{sol,fable,grok}.md`
from the supplied scratchpad. Claims were checked against code before revision; none required factual rejection.

- **Bytes/model (Sol 1, Fable 1, Grok 1): accepted** — pinned concrete relation-layer model, every-word Placed, real safety/projection and raw Arm64.run corollary (§1).
- **Coverage (Sol 1, Fable 2, Grok 1): accepted** — universal combined entry coverage and every-length/content existence in the kernel package, without execution premises (§1).
- **Ingress (Sol 2, Grok 3): accepted** — encoded prefix, actual-entry ghost snapshot, argument capture before scratch use and descriptor reloads (§§3, 5).
- **ABI (Fable 4): accepted** — external-return x18/x19–x29/v8–v15 preservation side theorem and audit entry (§§5, 7).
- **Narrow homes (Grok 2): accepted** — decoder limits checked; materialize out-of-range offsets, retain measured layout (§5).
- **Checker (Grok 3): accepted** — exclude x6/x18/x29/SP destinations, dereference ancestor inouts, check root-to-leaf overlaps and protect LR slots (§5).
- **Caller/malformed obligations (Grok 4, 6; Fable 8): accepted** — site-local numeric syntax/credits/tails, lexerS3 Hoare transport, assignment/descriptor/shift obligations (§6).
- **Contract/hash (Fable 5): accepted** — transport frozen ZContract using entry-independent execution/validation; manifest supersedes stale relationHash (§1).
- **Artifact equality (Fable 6, Grok 5): accepted** — mandatory kernel literal equality; extractor uses that literal; loaded comparison covers full called extent (§7).
- **Stop (Fable 3; differing keep comments): adapted** — keep 213-minute mandatory pause; fallback is per-function proof on owned words; LLP §4 deviation remains open to veto (§3).
- **Ownership (Fable 7, Grok 6; Sol dependency advice): accepted/adapted** — A owns first-freeze LexerS3/transports/guarantee Props; E owns adapter and named optional arm-d common file (§9).
- **Keep lists: retained** — generic completed-run simulation, universal IR proof, erased guards/executable predicates, all 18 bodies, static frames/spill-all/inout, checked encoder/no new forms, untrusted writer, resource invariants, deployment/trust disclosure and S4 reuse (§§1–9).
