# S3: frozen FragmentV1 lexer to Arm64 words

[inferred] Draft design by Codex, lane sc-s3design, 2026-10-24 Pacific; no backend or lexer theorem
implemented here. Scope: [LLP 0002.003 §§3.1–3.5, 4, 11.3, 11.6](../llp/0002.003-validated-native-backend.rfc.md).

[inferred] All choices below, including choices taken from the assignment, are proposals by this
lane or the orchestrator, not human ratification. [observed] Governing context: foundation is empty;
LLP 0000 and 0002.003 are Draft/current. The [scope
extension](../rules/NOT-DOING.md#scope-change--the-verified-fragment-lowering-2026-10-24) allows
this backend only. [FRAGMENT.md](FRAGMENT.md) §§2–4 and
[FragmentV1Relation.lean](../validator/Validator/Showcase/FragmentV1Relation.lean) pin the
operational and observation boundary. No new gate is proposed.

## 1. The theorem, and two prerequisite pin repairs

[observed] The requested headline, `FragmentV1.Refines lexer machine`, currently means:

```lean
def Refines (p : Program) (machine : MachineModel σ) : Prop :=
  ProgramContract p ∧ ∀ a m initial, InputContract p a m →
    MachineEntry p machine.mem machine.initialized machine.reg a m initial →
    ∃ ir, entryStart p a m = .ok ir ∧ RefinesAt p machine a ir initial
```

[observed] Its pointwise conclusion, which S3 must retain verbatim, is:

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

[observed] **The existing outer quantifier cannot establish this for an actual nonempty image.**
`InputContract` does not fix `a.imageBytes` to this image's length; `MachineEntry` fixes neither PC
nor image words nor x30 alignment/location. `entryCoverage` nevertheless supplies a matching state
for every InputContract. A temporary kernel-checked lemma derived `Refines p machine → InputContract
p a m → a.imageBytes = 4*machine.words.length` using only `entryCoverage` and `RefinesAt.1` (axioms:
propext, Quot.sound). Nothing in InputContract entails that equality. Independently, arbitrary PC
states with identical x0–x6/memory satisfy MachineEntry. This is an interface defect, not a guard
that the lexer proof can discharge.

[inferred] Lane A must make a reviewed, explicit relation re-pin before claiming S3: put concrete
`ArtifactEntry img a initial` in the outer hypotheses, retaining RefinesAt's entire conclusion.
ArtifactEntry checks exact extent, canonical pool placement, PC at the root entry, code/image nonwrap, aligned
x30 outside the entire image, and the private-frame footprint. Define it over actual Arm64 state,
never as a free client-supplied predicate. Retain existing entryCoverage and additionally prove
constructive coverage after overlaying the declared image into disjoint caller memory; exhibit at
least the empty-input placement. This must establish that the admitted starts exist, without
assuming any execution result.

[observed] The second parameter is already anticipated by FRAGMENT.md §2: `ir/Program.lean` has
`frameBytes := 0`, not usable spill storage. [inferred] Define `lexerS3` as the exact frozen Program
with only `entry.frameBytes := 25904` instantiated; retain alignment 8. Prove equality of all
functions, layouts, constants and other entry fields, and an entry/run transport lemma hiding this
extra unused IR buffer. Re-prove ProgramContract by kernel evaluation. The image manifest records
the frozen hashes, adaptation and new relation hash; never silently rewrite the 18 function bodies.

[inferred] The implementable headline after those repairs has this shape (new names below are
proposed APIs, not existing theorems):

```lean
theorem lexer_encoded_refines
    (hc : InputContract lexerS3 a m)
    (he : MachineEntry lexerS3 model.mem model.initialized model.reg a m initial)
    (ha : ArtifactEntry lexerImage a initial) :
    ∃ ir, entryStart lexerS3 a m = .ok ir ∧
      RefinesAt lexerS3 model a ir initial
-- Package with lexerS3's positive ProgramContract as repaired Refines.
```

[inferred] `model` is fixed to the image's instrumented Arm64 runner. Its state is `Arm64.State`
plus ghost initialized-byte bits and an entry snapshot; its run projects by a proved equation to
`Arm64.run`, fetching/decoding actual words. Stores initialize precisely their written bytes.
dataSafe checks every accessed byte, permissions, nonwrap and initialized reads, including spills.
Fetched PCs are code offsets, never pool words; the external return occurs first at the final step.
normalReturn checks that return PC; linkRestored compares x30 with the saved entry value. spConstant
quantifies every prefix, not just endpoints. The shared `observeChecked` reads machine memory and
x0/x1/x2. Scratch and unselected token contents remain hidden exactly as the quoted relation says.
All headline `#print axioms` reports must be subsets of propext, Classical.choice, Quot.sound.

## 2. Measurements of the frozen constructor tree

[observed] Run `python3 showcase/lexer/fragment/measure_lowering.py`. It compiles the 21 term
modules through Program (excluding ZContract), then traverses the actual Lean constructors; it does
not count printed substrings. The companion Lean file computes backward may-liveness after
guard/annotation erasure, with loop fixed points and nearest break/continue targets. Call-live is
the union of locals live across any call, including borrowed inout cells, not peak pressure; buffer
descriptors are separate. Source: [measurement](lexer/fragment/measure_lowering.lean).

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
  ArtifactEntry img a initial → StateRel p img ir initial →
  run p irFuel ir = result → observeResult a result = some o →
  AccessSafe p a irFuel ir →
  -- exists a finite encoded-word run, same o, all RefinesAt machine conjuncts
  MachineCompletion img a initial o
```

[inferred] Image includes words, code-offset bitmap, function/node boundaries, frame manifest, entry
offset, pool placements, decoded intentions and checked allocation. compile rejects invalid
programs, cycles, source access/forwarding of the private frame buffer, unsupported executable
operations/types, insufficient declared frame bytes, excess depth, bad offsets/encodings. Guards, facts and annotations
emit zero words; normal IR execution supplies their truth. Runtime predicates used by
assignments/branches are not erased. No runtime trap ABI is needed. The compiler theorem is
conditional; the lexer theorem must independently establish normal completion on **all**
contract-valid inputs.

[inferred] Prove expression recipes, location reads/writes and structured statement/continuation
simulation once. Use a node's structural path as its label key, and CodeBoundary-style
normal/return/break/continue exits. Simulation relates active locals/cells/descriptors and caller
continuations to fixed homes, register values and saved links; public memory agrees outside private
frames. Induct on finite IR execution, allowing zero machine steps for annotations, and use DAG
induction for calls. Derive fetch from placement plus store frames; do not take per-block fetch or
access correctness as caller hypotheses.

[observed] S1 §11.3 spent 1,711 program-specific word-proof lines and 71 lane minutes for the first
step including layer construction; the second needed 1,484 lines/19 minutes. UTF-8 §11.6 still
needed 1,585 program-specific word lines/37 minutes, beside 776 reusable lines. Existing Lower rules
and FragmentV1Lemmas provide ingredients, not this compiler theorem. [inferred] Even nine nontrivial
functions at the 19–37 minute observed word-proof cost suggest 171–333 minutes before the new
call/alias issues; this scaling estimate excludes the tiny predicates. A generic proof pays those
once and S4 changes only source safety contracts and a kernel compile equality. No full-memory or
instruction-count equality is carried through spills. This is the cheaper bet, not an observed cost
result.

[inferred] Stop accounting: record reusable compiler/simulation work, lexer IR obligations, word
instantiation, and packaging separately, with an inclusive total. At **213 agent-minutes** of word
composition (3×71, including newly required generic simulation, excluding IR safety and packaging),
pause that route and try producer (a), clang -O3, on the same full root/contract. Also flag more
than 5,133 image-specific proof lines (3×1,711). Give the alternative a bounded 71-minute
feasibility trial; preserve the same observations/ABI/safety claim, record sunk costs, and keep the
cheaper demonstrated route. Changing producer cannot discharge missing IR safety/termination facts.
No silent gate waiver or narrower scanning-only headline follows from this stop rule.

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

[observed] The model inventory is `Arm64.Decode.forms`; conformance is
[RECORD.md](../validator/conformance/RECORD.md). It already covers BL/RET, ADR, scalar memory sizes,
MADD, bitfields, variable shifts and conditional selects needed here. **Missing forms required by
the selected scalar lowering: none.** Exact potential additions if later choosing native integer
division: `UDIV Wd,Wn,Wm`, `UDIV Xd,Xn,Xm`, `SDIV Wd,Wn,Wm`, `SDIV Xd,Xn,Xm`; remainder would use
divide plus existing MSUB. They are not S3 requirements. [inferred] Any addition requires
decoder/semantics tests and a fresh conformance record on Studio A before an image using it is
accepted. No BLR, pointer-auth, BTI, stack probe, syscall, or compiler-generated helper is emitted
inside the image.

## 5. Frames, registers, and the checker

[inferred] x6 is the immutable frame-arena base; SP never participates in an address or destination.
x18 and x29 are untouched. Allocate from x9–x15 and x19–x28 (17 registers); x0–x5, x7–x8, x16–x17
are expression/address scratch. Prefer non-`$` locals, in declaration order, then generated names.
Force all address-taken roots and inout formals out of registers. The first allocator does no
splitting or sharing; its candidate is untrusted.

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
disjoint partitions. publish offsets from the measurement command and assert the compiler's manifest
equals them by kernel evaluation. All eight-byte homes fit unsigned scaled LDR/STR offsets from x6.
Byte buffer accesses still compute effective addresses; static frames remove push/pop and a moving
frame cursor, not all address arithmetic.

[inferred] Before a call spill every allocated caller register to its home; after return reload
them, then assign the callee result slots to destinations. This avoids trusting liveness even for
previously undefined locals (their hidden homes may receive arbitrary bits). Callee
arguments/results lie in its own disjoint frame. An acyclic graph means a function can never be
active twice, even at different call sites; siblings reuse their own frames sequentially. Every
callee saves BL's link in its own LR slot before another BL. Root saves entry x30 there and x19–x28
in the header; restore them at external return. Preserve x18/x29/SP and all vectors in the scalar
image. The host adapter handles the private x0/x1/x2 result bundle outside the proved core.

[inferred] The executable allocation/layout checker establishes local-name/type coverage, register
injectivity per function, forbidden-register exclusion, home/frame/temp/result nonoverlap and
bounds, alias-slot typing and stable address-taken roots, call-argument mode/layout agreement, all
caller saves and restores, LR ownership, and no active-frame overlap by DAG order. Prove checker
soundness once; register injectivity alone is insufficient. Do not infer alias identity from
identical local spelling across functions. Bad candidates return errors, and cannot enter
compile_simulates.

## 6. IR obligations and function contracts

[inferred] Build a Hoare layer over existing `step`, `Steps`, `run`, AccessSafe and initialized
bytes, with normal/returned/break/continue postconditions. Use `fuel_monotone`, `call_composition`,
nearest-loop laws and `nested_loop_rule` from FragmentV1Lemmas; add invariant-establishment and
well-founded rank rules, not another interpreter. Successful `run` alone is not enough: prove
observeResult succeeds, immutable regions stay fixed, and every prefix access is safe. Obtain finite
fuel by well-founded induction, then add interpreter administrative/call steps; no shared IR/machine
fuel bound.

| Guard kind | Required discharge facts [inferred] |
|---|---|
| Index/access | Local test for at/pool/prefix lookahead; cursor/endpoint loop invariants for scans; entry capacities/nonwrap; cross-function initialized token, level, saved and template-frame prefixes. |
| Overflow | Local branch inequalities; rank-safe cursor increments/subtractions; n ≤ 16,777,214 and capacity < 2^53; signed number-counter/exponent bounds propagated through calls. |
| Conversion | Eight executable range predicates retain code. Entry/loop bounds prove four conversion Options are Some when unwrapped; they are not extra assumptions. |
| Unwrap | Three emit u32 conversions and scan_line's column conversion from span bounds; template Option is Some on the preceding is_none=false path. |
| Assert | Five root asserts follow entry descriptors/capacities/constants exactly. UTF-8 validity supplies no capacity or initialization fact. |
| Loop clause | Prove entry and all required exit invariants, rank arithmetic/nonnegativity after true condition preparation, and independent decrease for each admitted back edge. Handle break/continue and return at their actual interpreter timing. |

[inferred] Prove the following contracts in DAG order; each includes termination, no
guard/annotation/malformed failure, declared writable footprint and initialized reads. Public
postconditions are abstract predicates over the actual frozen IR.

| Functions | Contract needed by callers |
|---|---|
| space/letter/digit/word/hex/punct | Total scalar predicates/code lookup, no accesses. |
| at | Total for every size index; returns byte only when i < length, else 0. |
| threshold_digit | Total for every size index; numeric pool bytes in 0..9, default 0, ASCII +48; read-only pool agreement proves its fact. |
| trimmed_end | begin ≤ result ≤ finish ≤ n; backwards cursor never underflows, including multibyte whitespace tests. |
| declaration | start ≤ limit ≤ n; counted length justifies each fixed keyword offset. |
| ident_end/vendor_end | start ≤ result ≤ limit ≤ n; vendor failure returns start; successful scan advances; +1 lookahead uses at and bounded arithmetic. |
| frame | Given at < capacity, initializes all four fields of exactly one scratch record. |
| template_end | start < limit ≤ n, sufficient token-tail space; returns None or Some end in (start,limit]; every pushed frame initialized, positive frames before top reads, frame/depth bounds; escaped cursor may reach limit+1. |
| number_overflows | A syntactically scanned numeric slice, not arbitrary bytes; mantissa counters ≤ slice length, exponent accumulator ≤ 655359, comparison ∈ {-1,0,1}; threshold loop bounded by 309. No float-correctness reproving is required for refinement of this frozen computation. |
| emit | If nref=0, one free token slot and bounded span/line/column; appends initialized record and count. After refusal it writes nothing. |
| scan_line | Safe initialized state and token-tail budget; successful cursor progress, bounded depth/seen and error column; refusal is normal output and preserves the stated recovery resources. |
| lex_spans | Compose all summaries, initialize levels, snapshot/restore only initialized prefixes; output counts/selected prefixes satisfy observeChecked, including empty input and stop at 20. |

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

[inferred] Link into the common harness with clang/ld outside the theorem. An independent
bounds-checked Mach-O reader finds the final symbols/section, extracts exactly the image extent, and
compares **every byte**, including pool and padding, with LE serialization of the theorem's words.
Require size, entry offset and constant offsets too; reject in-image relocation/fixup records. Check
loaded memory at the function address again before timing, then call that address, so link-time
rewriting/veneers cannot silently substitute different code. Bind the audit and benchmark to that
exact executable and image digest. Hashes identify artifacts; full byte equality is the check. A
generated Lean literal equality may additionally be kernel checked; kernel checking a literal does
not authenticate a file read or replace the loaded-byte check.

[inferred] `laser audit`'s conceptual trusted base remains LLP §3.1's: kernel; pinned Arm64
semantics plus Studio A conformance (including unaligned Normal memory behavior); FragmentV1
semantics/repaired statement and frozen/adapted IR; entry contract/layout/padding; source→IR front
end until S6; loader. The delta is the explicit relation re-pin, private frame size and
instrumented-runner projection definitions. The compiler, allocator, encoder, writer, C compiler,
assembler and linker gain no trusted status. The file/memory comparison is deployment evidence
linking the theorem artifact to the timed process; it does not prove the OS, harness or benchmark
correct.

## 8. S4, likely speed, and ranked risks

[observed] LLP §11.2 records a 26.0–36.9× C -O0/-O3 gap. Its minimum is parity with arm (c)
(1.89×/2.29× arm (b) at registration), plus the step/state bars; 1.25× arm (b) is the stretch.
[inferred] Expect the first scalar, mostly spilled image to be several times slower than arm (b),
and unlikely to meet that speed minimum; this is a planning estimate, not a measurement. S3's bar
remains the theorem, with the actual ratio reported. Cheap next choices: priority for loop counters,
immediate/address selection, branch-on-comparison, and checked liveness allowing several virtual
locals to share a register. That last checker needs interference validation; the initial injectivity
theorem alone does not cover it. Scalar copy/constant elimination needs a proved rewrite, not an
unchecked peephole.

[inferred] S4 composition variants reuse compile_simulates and kernel compile evaluation; re-prove
only changed IR summaries and their callers. Lane operations extend typed slots/encoder/simulation
using existing vector lemmas. Splicing S1's exact proved step requires a FragmentV1-to-Spec.step
bridge, register/ABI adapter, relocated fetch proof, token-credit and full-load/padding
preconditions. Its existing theorem is for a different embedding/private ABI, not a drop-in lemma
about ident_end; vendor names and refusal suppression need dispatch facts. Superoptimized blocks
require kernel-checked equivalence lifted through the same state/footprint relation; an SMT success
string alone is not a proof.

[inferred] Ranked risks: (1) relation/zero-frame pin mismatch must be resolved before a headline
theorem; (2) root token/indent/template resource invariants may expose an actual valid-input
counterexample, requiring an explicit S2 fix and re-freeze, not stronger caller assumptions; (3)
generic alias/call simulation may hit the stop budget; (4) large kernel compile/contract equalities
may be slow (S2 contract already took ~182 s); split certificates by function while retaining one
root theorem; (5) poor first-image speed requires S4 work; (6) object/loader integration must check
the whole image, not only opcodes.

## 9. Five implementation lanes

[inferred] Estimates are agent-hours, not promised elapsed time. Dependencies refer to checked
interfaces, not waiting for every theorem in the upstream lane. One coordinator owns final
integration; file ownership below is disjoint.

| Lane / owned paths | Work, dependency and done-when | Estimate |
|---|---|---|
| A: `validator/Validator/Lower/FragmentV1/`, existing `Showcase/FragmentV1Relation.lean`, new `Showcase/FragmentV1Hoare.lean` | First publish repaired entry/model, Image/StateRel/Hoare interfaces. Prove instrumented runner projection, construct/call/loop simulation and compile_simulates using B's checker/encoding contracts. Done: generic theorem, coverage witness, standard axiom report. | 2–3.5 h word work; 1–2 h interfaces/Hoare |
| B: `validator/Validator/Lower/FragmentV1Alloc/`, `.../FragmentV1Encode/` | After A's data types: executable plan, checked mapping, encoder and placement. Done: soundness/round trips, all 18 functions compile by kernel evaluation, exact 25,904-byte manifest, no new instruction forms. | 1.5–2.5 h |
| C: `validator/Validator/Showcase/LexerLeaf/` | After A's Hoare signatures: all 16 helpers other than scan_line/root, including numbers/template and reusable emit contracts parameterized by resource budgets. Done: universally quantified summaries over exact frozen definitions, no golden assumptions. | 3–6 h |
| D: `validator/Validator/Showcase/LexerCore/` | Start credit/initialized-state lemmas with A; consume C's contracts. Prove scan_line and root totality/safety, frame adaptation, then instantiate word theorem. Own only new S3 import/audit wrapper `Validator/S3.lean`. Done: repaired Refines headline and kernel axiom report, no open hypotheses beyond entry. | 4–8 h |
| E: `showcase/lexer/arm-d/` | Start with A's manifest schema, consume B's export. Writer, independent extractor and common-harness adapter, loaded-byte check, test/dev equality, unofficial speed ratio. Done: object and linked/loaded bytes equal theorem image, entry preserved, all projected goldens equal; official Studio A run delegated to orchestrator. | 1–2 h |

[inferred] Freeze A's types/signatures first (target 20–30 minutes), then B/C/D/E can proceed
concurrently. Coordinator owns root imports/CLI and an async build driver: compile unchanged frozen
terms to an isolated LEAN_PATH, then new proof modules in import order, as the measurement runner
does. No duplicate authoritative terms. Later `laser audit` edits are integration work. Log word-composition
agent-minutes across A/B/D for the 213-minute stop rule; the range above can trigger it. S3 cannot
finish while C/D's universal IR proof remains incomplete, even if native comparisons pass.

## 10. Exclusions and this design lane's evidence

[inferred] No general optimizer/backend, other ISA, ELF writer, source→IR proof, float conversion
proof, lanes bridge claim, lexer semantic redesign, new blocking gate, remote execution or
implementation in this lane. S4 speed wins and Studio A conformance/benchmarks are subsequent work.
No image or theorem is delivered by this document; the pin defects are explicit implementation
prerequisites.

[observed] UTC (`date -u`): start `2026-10-25T02:50:01Z`; measurements `2026-10-25T02:58:37Z`;
draft `2026-10-25T03:03:23Z`; end `2026-10-25T03:13:07Z`.

[observed] Verification: 18 functions measured; 57 required forms decoded/covered; entry-gap lemma
kernel checked. `npm run check`: 22/22 caps, issue/LLP validation passed (127 docs, 755 references).
Quotes/tables/whitespace checked directly; the gate sees tracked files only: rerun after adding.
