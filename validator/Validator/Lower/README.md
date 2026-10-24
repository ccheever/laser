[observed] Phase 2 proves the original **84 encoded words / 336 bytes** from
entry to return. The words in [IdentImage.lean](IdentImage.lean) and the native
assembly are unchanged. The entry state may contain arbitrary scalar/vector
scratch registers, flags, and SP. [Theorem.lean](Theorem.lean) proves the full
fragment-state projection and composes with `IdentStep.correct` to `Spec.step`.
The same run carries kernel-checked PC, SP, and data-address safety.

[observed] The exact public statements below are in namespace `Validator.Lower`.
`Arm64.run` fetches four bytes from memory and decodes them on each step; no
hand-built instruction is a parameter of either theorem.

```lean
theorem encoded_refines_fragment (a : Showcase.Spec.Args) (base ret : Addr) (s : Arm64.State)
    (h : Entry a base ret s) :
    ∃ k u t, k ≤ stepBound a ∧ Arm64.run k s = some u ∧ u.pc = ret ∧
      Showcase.exec (a.n+2) Showcase.IdentStep.program (view s) = some t ∧
      view u = t ∧ u.sp = s.sp ∧ u.x 30 = s.x 30 ∧ LegalRun base ret s k ∧ MemorySafeRun a s k u

theorem encoded_refines_spec (a : Showcase.Spec.Args) (base ret : Addr) (s : Arm64.State)
    (h : Entry a base ret s) :
    ∃ k u, k ≤ stepBound a ∧ Arm64.run k s = some u ∧ u.pc = ret ∧
      observe u = Showcase.Spec.step s.mem a ∧
      Showcase.IdentStep.run s.mem a = some (observe u) ∧ u.sp = s.sp ∧ u.x 30 = s.x 30 ∧ LegalRun base ret s k ∧ MemorySafeRun a s k u
```

[observed] Their auxiliary definitions, from `Theorem.lean`, `Prefixes.lean`,
`Footprints.lean`, and `AccessTrace.lean`, are:

```lean
def stepBound (a : Showcase.Spec.Args) : Nat := 46*(a.n+2)+42

def LegalRun (base ret : Addr) (s : Arm64.State) (n : Nat) : Prop :=
  ∀ k, k ≤ n → ∀ t, Arm64.run k s = some t →
    (k < n → t.pc.toNat % 4 = 0 ∧ (imageRegion base).Contains t.pc ∧ t.pc ≠ ret) ∧
    (k = n → t.pc = ret ∧ t.pc.toNat % 4 = 0) ∧ t.sp = s.sp

def MemorySafeRun (a : Showcase.Spec.Args) (s : Arm64.State)
    (n : Nat) (u : Arm64.State) : Prop :=
  ∃ events, runTrace n s = some (u,events) ∧ ∀ e ∈ events, Allowed a e

def Allowed (a : Showcase.Spec.Args) (e : Access) : Prop :=
  ∀ k, k < e.bytes →
    (if e.load then sourceRegion a else outputRegion a).Contains
      (e.addr+BitVec.ofNat 64 k)
```

[observed] `view u = t` includes all 24 fragment scalar registers, all 24 vector
registers, and equality of the entire memory function. It includes the requested
x1, x9, and memory observations. `observe` projects cursor, token-written flag,
and memory; `IdentStep.run` uses its canonical initial state. The second theorem
uses the existing `IdentStep.correct` in its final composition.

[observed] `Entry` in [Contract.lean](Contract.lean) requires `Spec.Contract`,
word placement, a nonwrapping image, image/output disjointness, aligned entry
and return addresses, LR equal to the return address outside the image, and the five argument registers. It imposes no scratch or SP
initialization. Source/output disjointness and their nonwrapping bounds come from
`Spec.Contract`. `image_no_sp` checks that every decoded image instruction avoids
SP; `LegalRun` additionally proves that every reached state's SP is unchanged,
that every pre-final PC is aligned and inside the image, and that `ret` is
first reached at the final step (using `Entry.returnOutside`). Both headline
theorems explicitly preserve x30. Neither entry contract requires image/source
disjointness: loads may read code bytes; output/code separation preserves fetches.
`Stack.lean` and all reserved-stack assumptions were removed.

[observed] `runTrace` fetches and decodes exactly as `Arm64.run`; the trace records
each scalar/vector/pair/literal data access with its address and byte count.
`runTrace_agrees` proves equality after projecting away the events. `Allowed`
checks **every addressed byte**, so the theorem proves all loads are inside
`[src,src+n+64)` and all stores inside `[out,out+16)`. Instruction fetches are
covered by placement and `LegalRun`. This image has no literal loads, so its
buffer-safety statement needs no literal-region exception.

[observed] The code-preservation and loop statements include:

```lean
theorem framed_fetches (a : Showcase.Spec.Args) (base : Addr)
    (hn : (imageRegion base).NoWrap) (hd : (imageRegion base).Disjoint (outputRegion a))
    (is : List Arm64.Instr) (s : Arm64.State) (hp : Placed s.mem base)
    (h : FramedPath base (outputRegion a) is s) : Fetches is s

theorem loop_simulation (c : Showcase.Cond) (b : Showcase.Stmt) (hb : loopFree b = true)
    (f : Nat) (s : Arm64.State) (t : Showcase.State)
    (he : Showcase.exec f (.while c b) (view s) = some t) :
    ∃ is, loopPath f c b s = some is ∧ view (execList is s) = t ∧
      (execList is s).pc = s.pc + BitVec.ofNat 64 (4*((code b).length+3)) ∧
      is.length ≤ ((code b).length+3)*f+2

theorem stepTrace_agrees (s : Arm64.State) : (stepTrace s).map Prod.fst = Arm64.step s

theorem runTrace_agrees (n : Nat) (s : Arm64.State) :
    (runTrace n s).map Prod.fst = Arm64.run n s
```

[observed] `FramedPath` certifies the image word at each PC and a byte frame outside
the output record after each instruction. `placed_frame` preserves every encoded
word across those frames; `framed_fetches` derives the formerly explicit fetch
premises at all evolving states, including both backward branches. `loopPath`
follows the fragment's fuel semantics: false tests consume no source fuel; true
tests decrement it before the body and recursive loop. `ScanInv` and `body_inv`
bound the cursor by n at every iteration using the newline sentinel.

[observed] All four conservative constructors have generic simulation proofs in
[Instructions.lean](Instructions.lean), including register aliasing:

```lean
theorem umov_correct (d : XReg) (a : VReg) (j : Fin 16) : Correct (.umov d a j)
theorem vconst_correct (d : VReg) (v : BitVec 128) : Correct (.vconst d v)
theorem vshr_correct (d a : VReg) (k : Fin 8) : Correct (.vshr d a k)
theorem vext_correct (d a b : VReg) (k : Fin 16) : Correct (.vext d a b k)

theorem vconst_correct_at (d : VReg) (v : BitVec 128) (off : Addr) (s : Arm64.State)
    (h : s.mem.readLE (s.pc+off) 16 = v) :
    view (Arm64.exec (lowerLiteral d off) s) = Showcase.Instr.eval (view s) (.vconst d v)

theorem literal_encoding : ∀ d : VReg,
    Arm64.decode (0x9c000040#32 ||| (vr d).setWidth 32) = some (lowerLiteral d 8)
```

[observed] UMOV uses W32 byte extraction, zero extended to x64. A nonzero byte
shift uses USHR; zero uses ORR with both source operands equal. EXT uses the
concatenation of its two source vectors. `lowerLiteral` accepts a relocated
PC-relative pool offset. `literal_encoding` checks the encoded LDR Q form for
every allocated vector register. No required Arm64 encoding or semantic form
was missing, and no `Arm64/`, `Showcase/`, or `Core.lean` source was changed.

[observed] `Correct (.vconst d v)` has the premise
`s.mem.readLE (s.pc+4) 16 = v` for `lower`'s canonical single-load form;
`vconst_correct_at` states the arbitrary-offset version explicitly. Pool placement
and the loaded value must be certified by a producer. `loopFree` excludes
relocated literals as well as while statements, so closed-block results never
silently assume a literal's value. The original function uses MOVI constants;
this work proves the new operations generically, not a second variant image.

[observed] [Axioms.lean](Axioms.lean) issues `#print axioms` for **197 public
Lower theorems**, including every statement above. The private bit-position
helper is printed in `VectorBridge.lean`. The final audit reports 116 theorem
sets `{propext, Quot.sound}`, 65 sets `{propext, Classical.choice, Quot.sound}`,
6 sets `{propext}`, and 10 empty sets. In particular:

```lean
#print axioms Validator.Lower.encoded_refines_fragment
-- [propext, Classical.choice, Quot.sound]
#print axioms Validator.Lower.encoded_refines_spec
-- [propext, Classical.choice, Quot.sound]
#print axioms Validator.Lower.loop_simulation
-- [propext, Classical.choice, Quot.sound]
#print axioms Validator.Lower.framed_fetches
-- [propext, Quot.sound]
#print axioms Validator.Lower.runTrace_agrees
-- [propext, Quot.sound]
```

[observed] Every other public theorem's exact set is printed by the audit command
below. All proofs are kernel checked. No `sorry`, new `axiom`, `native_decide`,
`bv_decide`, external Lean dependency, or additional trusted oracle was introduced.
The trusted model boundary remains the definitions of the Arm64 decoder/executor,
shared byte memory, and fragment semantics; hardware/model conformance remains
separate evidence.

[observed] Physical source lines include imports, comments, and local axiom
printouts. The classification is conservative at file granularity: an image-bound
file counts as this step's obligations even when it contains reusable helpers.
Only files with no fixed image/program dependency count as layer investment.

| File | Layer investment | This step | Evidence/audit |
|---|---:|---:|---:|
| AccessTrace.lean | 60 | — | — |
| Axioms.lean | — | — | 205 |
| Blocks.lean | — | 97 | — |
| BranchPaths.lean | — | 90 | — |
| BufferFacts.lean | — | 72 | — |
| Check.lean | — | — | 79 |
| Conditions.lean | 69 | — | — |
| Contract.lean | — | 50 | — |
| ExecRules.lean | 81 | — | — |
| Fetch.lean | — | 63 | — |
| Footprints.lean | 123 | — | — |
| Function.lean | — | 198 | — |
| IdentImage.lean | — | 206 | — |
| ImagePaths.lean | — | 105 | — |
| Instructions.lean | 249 | — | — |
| LoopFetch.lean | — | 57 | — |
| Loops.lean | 96 | — | — |
| MachineFacts.lean | — | 90 | — |
| Placement.lean | — | 87 | — |
| Prefixes.lean | — | 86 | — |
| ProgramCounter.lean | 63 | — | — |
| Refinement.lean | 26 | — | — |
| ScalarBridge.lean | 85 | — | — |
| ScanSafety.lean | — | 105 | — |
| Scanning.lean | — | 100 | — |
| Segments.lean | — | 134 | — |
| Simulation.lean | 96 | — | — |
| Source.lean | — | 95 | — |
| Structured.lean | 181 | — | — |
| Theorem.lean | — | 76 | — |
| VectorBridge.lean | 84 | — | — |
| **Total** | **1213** | **1711** | **284** |

[observed] The import wrapper `../Lower.lean` is 2 more lines. Existing unchanged
native evidence files are `../../lower/check_image.py` (41), `ident_step.s` (102),
and `run_image.c` (102). Compared with phase 1's recorded 811/383/196 split,
the increases are 402 layer lines, 1,328 step lines, and 88 evidence lines.
These are source-size costs, not a timing estimate for a second program.

[observed] Clean `Validator.Lower` build: **16.73 seconds real**, 30.77 seconds user,
6.87 seconds system, 152 jobs. Only Lower's generated Lean/C build outputs and
its import wrapper's generated outputs were removed; upstream caches were kept.
The earlier phase-1 measurement was 9.98 seconds. Build warnings are Lean style
lints; all theorem audits contain only the standard axiom sets above.

[observed] Verification commands, from `validator/` unless noted:

```sh
lake build Validator.Lower
lake build
lake env lean Validator/Lower/Axioms.lean
lake exe arm64-tests
python3 lower/check_image.py --header /tmp/sc_lower_phase2/sc_lower_image.h
clang -O2 -Wall -Wextra -Werror -I/tmp/sc_lower_phase2 lower/run_image.c -o /tmp/sc_lower_phase2/run
/tmp/sc_lower_phase2/run /tmp/sc_lower_phase2/samples.txt
lake exe lower-check /tmp/sc_lower_phase2/samples.txt
```

[observed] Final results: the clean Lower build and 197-theorem audit passed;
Arm64 tests passed 851 positive / 58 negative decode cases, 425 execution cases,
and 16,448 mask cases with zero failures. Clang's text equals all 84 words with
zero relocations. The native image passed 30,000 deterministic cases, preserving
source+padding and output guards. The replay passed all 374 shared native/model/
Spec samples and 290,520 byte comparisons. `lake build` passed all 202 jobs. From the repository root, `npm run check`
passed 22/22 caps regressions, issue formatting, and 127 LLP documents / 578
references with zero errors in 3.80 seconds. `git diff --check` passed. The gate
inspects tracked files; this lane cannot stage its 17 new modules, so the
orchestrator must rerun it after adding them. The clean Lean build and direct
source-cap/proof-construct audit included all new modules.

[observed] Created modules: `AccessTrace`, `BranchPaths`, `BufferFacts`, `Fetch`,
`Footprints`, `Function`, `ImagePaths`, `LoopFetch`, `Loops`, `MachineFacts`,
`Placement`, `Prefixes`, `ScanSafety`, `Scanning`, `Segments`, `Source`, and
`Theorem`. Changed `../Lower.lean`, `Axioms`, `Blocks`, `Contract`, `ExecRules`,
`Instructions`, `Simulation`, `Structured`, and this README. Deleted `Stack.lean`.
All paths are under `validator/Validator/Lower/` except the import wrapper.

[observed] During development, `lake build Validator.Lower` and builds of
`Placement`, `Fetch`, `ImagePaths`, `Loops`, `Segments`, `BranchPaths`, `Source`,
`LoopFetch`, `Scanning`, `MachineFacts`, `AccessTrace`, `Function`, `Prefixes`,
`Theorem`, `Footprints`, `BufferFacts`, and `ScanSafety` were used for incremental
verification. `lake env lean` also checked `Placement`, `ImagePaths`, `Function`,
`MachineFacts`, and scratch files under `/tmp` to inspect Lean goals and lemma
types. Temporary type, parser, simplifier, timeout, and kernel-recursion failures
were resolved before the final clean build. Two integration-command failures
were corrected: an explicit `-include` duplicated the test header, and the first
replay build overlapped output cleanup; the final commands above passed.

[inferred] Decisions beyond the brief: add return-address alignment because a
misaligned LR cannot satisfy the requested all-PC alignment conclusion; drop the
unused stack region rather than constrain SP; retain the existing 84 words and
private x24/v24 ABI; generalize the source proof in Lower to accept arbitrary
scratch; use output byte frames for self-modifying-code exclusion; record a
separate, proved-agreeing data-access trace; use the conservative per-loop-fuel
bound rather than attempt a tight cycle/iteration bound; keep literal-value
premises explicit; and use the conservative file-level cost attribution above.

[observed] The difficult work was controlling Lean's definitional equality across
large functional machine states, the literal pool-value premise, and preserving
both PC arithmetic and memory through conditional/backward edges. Expanding
whole native states caused timeouts; abstract intermediate states with named
execution equalities, small segment certificates, and source footprints made
the checked proofs compact and the clean build short. An exhaustive image-wide
SP/LR proof also caused kernel recursion/timeouts; a reusable static instruction
predicate plus one checked image certificate replaced it. There is no open
proof obligation against this function's requested model-level theorem. A
whole-function theorem for the separate S1 variant remains outside this brief.

[observed] UTC milestones from `date -u`, all on 2026-10-24:

| Milestone | Timestamp |
|---|---|
| Start | 18:41:22 |
| Build restored | 18:44:27 |
| Fetches derived for all blocks and backward edges | 19:03:21 |
| Generic loop theorem kernel checked | 18:53:48 |
| Encoded-word theorem | 19:11:55 |
| Composition with IdentStep.correct | 19:11:55 |
| Address safety | 19:18:02 |
| End | 19:27:27 |

[observed] The generic loop induction finished while block fetch instantiation
was still being simplified; these timestamps preserve their actual order.
Foundation remains empty and LLP 0002.003 remains Draft/current. The explicit
lane assignment authorizes this implementation; no new gate, dependency, LLP,
or issue tracker was added. No files were staged or committed.

[observed] Review fix round 1: the first image's private ABI may write **x1,
x5–x12, x24; v0–v6, v8–v15, v24; NZCV; and the 16-byte output record**.
v8–v15 are the constant vector registers. x1 and x9 are the cursor and flag
results. x0, x2–x4, SP and x30 are preserved by the image. The adapter's `BLR`
additionally writes x30, so its inline assembly declares that clobber; x1 is a
read/write operand, x9 an output operand, and all remaining image writes are
clobbers (`cc` for NZCV and `memory` for the output). The variant additionally
writes v7 and does not write x24; `SC_LOWER_VARIANT` in the generated header
selects exactly those differences. Sources: `../../lower/ident_step.s`,
`../../lower/ident_step2.s`, `../../lower/run_image.c`, `MachineFacts.lean`,
`Variant/StepMachine.lean`, and both theorem modules.

[inferred] The hardware trusted base includes **unaligned Normal-memory data
accesses do not fault at EL0 (macOS, Linux)**. The first image loads 16 bytes at
`src+p` and `src+p+1`; the variant loads at `src+p` and `src+p+16` and reads
4-byte-aligned literal tables, so neither image requires 16-byte data alignment.
The model has no alignment faults (`../Arm64/Memory.lean`). [observed] The
[conformance record](../../conformance/RECORD.md#per-form-results-and-coverage)
reports 256/256 passes each for `ldr.q.literal`, `ldr.q.register`,
`ldr.q.unsigned`, and `ld1.base`; its
[placement and memory description](../../conformance/README.md#placement-capture-and-memory)
and [sampling ranges](../../conformance/README.md#ranges-and-mandatory-classes)
include unaligned ordinary data and literal accesses. This is finite macOS
hardware evidence; Linux is an explicit deployment assumption, not a recorded
Linux conformance run.

[observed] Review-fix verification (2026-10-24): after `lake clean` (no compiled
Lean modules remained), `/usr/bin/time -p lake build` passed all 265 jobs in
**30.70 s real / 74.74 s user / 15.88 s sys**. Direct `#print axioms` on both
headline theorems in both namespaces reports only
`[propext, Classical.choice, Quot.sound]`. Both image checks matched all 84/159
words with no relocations, both `clang -O2 -Wall -Wextra -Werror` harness builds
passed, and each native run passed 30,000 cases. `lake exe lower-check` and
`lake exe lower-check2` passed 374 shared samples each, with 290,520/402,720
byte comparisons respectively. `lake exe arm64-tests` passed 887 positive /
57 negative decode cases, 425 execution cases and 16,448 mask cases, zero
failures. Source assertions covered all 53 Lower Lean files (under 1,500 lines,
no `sorry`, `axiom`, or `native_decide`); Arm64/Showcase definitions and both
encoded images remain unchanged. The four headline statements above and in
`Variant/README.md` were checked verbatim against the theorem sources.
