[observed] Phase 1 hand-lowers the S1 identifier/whitespace step to 84 literal
Arm64 words (336 bytes), with the readable twin in
[`../../lower/ident_step.s`](../../lower/ident_step.s). `IdentImage.decodes`
checks the entire intended instruction list with kernel `decide`.
[`Blocks.lean`](Blocks.lean) connects each of five word slices to its lowering
and proves full register/vector/memory simulation and the exit PC.

[observed] The block execution theorems have an explicit `Fetches` premise:
the selected instruction must be present at every evolving machine PC.
They are local block results, not the universal entry-to-return theorem.
Phase 2 must discharge instruction availability from image placement and code
preservation, prove both loops and termination, compose the function with
`IdentStep.correct`, and prove data-address safety. The entry contract permits
arbitrary caller scratch registers; relating that entry to the zero-filled
`IdentStep.initial` also requires scratch-initialization irrelevance at composition.

[observed] The generic layer proves every `Showcase.Instr` constructor, with
arbitrary fragment registers/immediates and register aliasing. `Structured`
handles sequencing and both conditional layouts; `ProgramCounter` accounts for
forward branches. `block_refinement` in `Refinement.lean` preserves the entire memory
function, all 24 scalar locals and all 24 vector locals. `loopFree` excludes
while statements from the fragment-interpreter theorem. `code` and `trace`
intentionally do not implement loops in this phase.

[observed] The concrete block boundaries are:

| Block | Start byte | Exit byte | Static words |
|---|---:|---:|---:|
| constants | 0 | 32 | 8 |
| spaceBody | 44 | 92 | 12 |
| starts | 96 | 148 | 13 |
| identBody | 172 | 284 | 28 |
| emit | 288 | 332 | 11 |

[inferred] Decisions not fixed by the brief: x24 and v24 are reserved temporaries,
leaving all 24 fragment locals observable; logical immediates uniformly use MOVZ
plus a register operation; conditionals omit the unconditional branch when the
false arm is `skip`. The image uses the private fragment ABI and clobbers
callee-saved registers, so the C harness declares the clobbers and lets clang
provide the C-ABI adapter. `Entry` constrains only the five argument registers,
PC, LR, SP and placement, rather than adding zero-initialized scratch assumptions.
The reserved, disjoint stack region may have zero size; the image has no SP-based
memory instruction (`Stack.image_no_stack_address`). There are no runtime calls,
relocations, stack spills, external dependencies, assembler-produced trusted words,
or changes to `Arm64/`, `Showcase/`, or `Core.lean` in this lane.

[observed] Reproduce from `validator/` (the last two commands are from the repo root):

```sh
python3 lower/check_image.py --header /tmp/sc_lower_image.h
clang -O2 -Wall -Wextra -Werror -I/tmp lower/run_image.c -o /tmp/sc_lower_run
/tmp/sc_lower_run /tmp/sc_lower_samples.txt
lake exe lower-check /tmp/sc_lower_samples.txt
lake env lean Validator/Lower/Axioms.lean
lake build
```

```sh
npm run check
git diff --check
```

[observed] The assembler comparison passed for all 84 words with zero relocations.
The native test passed 30,000 deterministic cases (seed `0x51cafe`), including
all byte values, long whitespace/identifier runs, varying tails/cursors/line
state, hyphens at vector boundaries, and arbitrary bytes. It compares cursor,
flag, all 16 record bytes, output guards and source+padding. MAP_JIT,
`pthread_jit_write_protect_np` and `sys_icache_invalidate` worked in this sandbox.
The same 374 saved inputs passed the Lean Arm64 model and `Spec.step`, including
290,520 byte comparisons over source/padding, code, output and guards.

[observed] `Axioms.lean` prints all 108 public theorem axiom sets. Each is a subset
of `propext`, `Classical.choice`, `Quot.sound`. The private bit-position helper,
printed in `VectorBridge`, uses no axioms. No proof uses `sorry`, new axioms,
`native_decide`, or `bv_decide`. `lake build` passes without Lower warnings.
The final clean-Lower rebuild took **9.98 seconds** (`/usr/bin/time -p lake build
Validator.Lower`, 80 jobs, completed 18:37:53 UTC): only Lower Lean build artifacts
were removed, retaining upstream Arm64/Showcase caches.

[observed] `npm run check` passed: 22/22 caps regression tests, issue formatting,
and 127 LLP documents / 507 references with zero errors, in 3.62 seconds.
`git diff --check` passed. The repository gate inspects tracked files; this lane
has not staged or committed anything, as instructed. The orchestrator must rerun
the gate after staging the new files.

[observed] Physical source lines, including comments and local axiom printouts:

| Category | File | Lines |
|---|---|---:|
| Layer investment | Simulation.lean | 95 |
| Layer investment | ExecRules.lean | 63 |
| Layer investment | ScalarBridge.lean | 85 |
| Layer investment | VectorBridge.lean | 84 |
| Layer investment | Instructions.lean | 183 |
| Layer investment | Conditions.lean | 69 |
| Layer investment | Structured.lean | 143 |
| Layer investment | ProgramCounter.lean | 63 |
| Layer investment | Refinement.lean | 26 |
| **Layer total** | | **811** |
| Step image/contract/obligations | IdentImage.lean | 206 |
| Step image/contract/obligations | Contract.lean | 54 |
| Step image/contract/obligations | Blocks.lean | 97 |
| Step image/contract/obligations | Stack.lean | 26 |
| **Step total** | | **383** |
| Evidence/audit | Check.lean | 79 |
| Evidence/audit | Axioms.lean | 117 |
| **Evidence/audit total** | | **196** |
| Import wrapper | ../Lower.lean | 4 |
| Evidence | ../../lower/check_image.py | 41 |
| Evidence | ../../lower/ident_step.s | 102 |
| Evidence | ../../lower/run_image.c | 102 |

[observed] The difficult proofs were matching the ISA's OR-of-shifted-lanes to
the fragment's concatenated lanes (especially alternating-nibble SHRN), proving
unsigned CMP carry from a 65-bit sum, and handling conditional PC joins.
Lean's dependent `Width.bits` and normalized numerals impeded simplification;
local `backward.isDefEq.respectTransparency false` restores tactic unification,
without changing kernel checking. Dispatcher equations in `ExecRules` avoid
reaching into the ISA's private `execData` implementation. A broad vector
congruence attempt timed out at 90 seconds and was replaced with explicit bit
positions. An optional exhaustive SP-preservation proof was dropped after its
three failed rounds; the requested unused-stack statement has the static decoded
instruction check. No Arm64 model bug or missing image instruction was found.

[observed] Orientation: foundation is empty; the governing root LLP 0000 and
LLP 0002.003 remain Draft/current. This lane implements §§3.1, 3.2, 3.4 and the
S1 block work under the explicit assignment, adds no gate/dependency, and needs
no LLP status update or skill hand-off.

[observed] UTC milestones from `date -u` on 2026-10-24:

| Milestone | Time |
|---|---|
| Start | 18:14:31 |
| Image + assembler comparison and kernel decode checked | 18:16:29 |
| Native run | 18:16:26 |
| Simulation relation checked | 18:17:35 |
| Generic per-construct lemmas checked | 18:30:23 |
| Five block proofs checked | 18:32:36 |
| End | 18:39:36 |

[observed] Native execution completed before the final decode-proof check; the
timestamps retain that order. No speed or whole-function correctness claim is made here.
