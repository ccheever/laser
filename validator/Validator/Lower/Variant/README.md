# Timed word-level re-proof: IdentStep2

[observed] `StepTheorem.lean` proves `encoded_refines_fragment` and
`encoded_refines_spec` for `IdentStep2.program`, composing the latter with
`IdentStep2.correct`. `StepImage.lean` contains 159 literal words: 151 executable
words followed by two 16-byte tables. The theorem fetches those words from the
same byte memory used by the source and output; instructions are not theorem
parameters. Sources: `StepImage.lean`, `StepTheorem.lean`, `StepPool.lean`.

[observed] The entry contract retains the first function's private x0–x23/v0–v23
ABI, reserved x24/v24, source plus 64-byte padding, 16-byte output, return-address
alignment, region separation, and no-wrap assumptions. Its full-image placement
covers the literal words. `pool_placed` derives both vector table values from
that placement; there are no extra constant-value input assumptions. Sources:
`StepContract.lean`, `StepPool.lean`, `LayerLiteral.lean`.

[observed] The bound is `112*(a.n+2)+43` machine instructions. `LegalRun` proves
SP preservation at every prefix through return, an aligned PC inside the
**604-byte executable region** and unequal to `ret` before the final step,
and an aligned PC equal to `ret` at the final step. `Entry.returnOutside`
discharges first arrival. Both headline theorems explicitly preserve x30.
`LegalRun` excludes the literal pool from executable PCs. `MemorySafeRunWith` records every actual data access
and allows reads only in source/padding or the **32 literal bytes**, and writes
only in the output record. Whole-state `view` equality includes all fragment
registers and the entire memory function. Sources: `StepTheorem.lean`,
`StepPrefixes.lean`, `StepSafety.lean`, `LayerAccess.lean`.

[observed] Original `Arm64/`, `Showcase/`, and first-step `Lower/` sources remain
unchanged (`git diff --quiet` on those tracked directories passed). The only
existing import change is `../Lower.lean`, which imports `StepAxioms`. All new
generic proofs live in `Layer*.lean`; image-bound obligations live in `Step*.lean`.
No subagents, git staging, or commits were used.

[observed] Cost in physical Lean lines, including imports/comments/printouts,
measured with Python `splitlines()`; classification is conservative by file:

| File | New layer | Variant obligations | Evidence/audit |
|---|---:|---:|---:|
| LayerAccess.lean | 65 | | |
| LayerExtra.lean | 64 | | |
| LayerLiteral.lean | 30 | | |
| StepAxioms.lean | | | 65 |
| StepBlocks.lean | | 75 | |
| StepBranchPaths.lean | | 90 | |
| StepCheck.lean | | | 79 |
| StepContract.lean | | 45 | |
| StepFetch.lean | | 62 | |
| StepFunction.lean | | 185 | |
| StepImage.lean | | 196 | |
| StepImagePaths.lean | | 99 | |
| StepLoopFetch.lean | | 57 | |
| StepMachine.lean | | 30 | |
| StepPlacement.lean | | 41 | |
| StepPool.lean | | 27 | |
| StepPrefixes.lean | | 87 | |
| StepSafety.lean | | 127 | |
| StepScanning.lean | | 99 | |
| StepSegments.lean | | 87 | |
| StepSource.lean | | 99 | |
| StepTheorem.lean | | 78 | |
| **Total** | **159** | **1484** | **144** |

[observed] Other source sizes: new `lower/ident_step2.s` 113 lines; changed `lower/check_image.py` 42, `lower/run_image.c` 102, `lakefile.toml` 30, and `Validator/Lower.lean` 3. These are image evidence/build wiring, excluded from the Lean cost totals.

[observed] The 1,213-line existing layer is imported unchanged. Another **26
unchanged declarations / 194 physical declaration lines** originally classified
as first-step function obligations are directly reused: Region/source/output
(8), byte frames/address arithmetic (36), Plain and machine-memory helpers (29),
Stable and SP/LR preservation (41), interpreter-function and while-register helpers
(19), source/output spans and emitter footprints (25), and loop access induction
(36). Sources: first-step `Contract`, `Placement`, `Segments`, `MachineFacts`,
`Function`, `BufferFacts`, and `ScanSafety`; counts exclude blank separators.
Merely importing an unused old theorem is not counted as reuse.

[observed] Of the 1,484 newly written variant-obligation lines, **1,059** occupy
adapted placement/path/loop/source/function/theorem files. **425** occupy the
new image (196), literal initialization/safety (75), pool certificate (27), and
mixed block/paired safety file (127), conservatively counted as rewritten/mixed.
This is file-level attribution of new source, not a claim that 425 original
lines were replaced. `StepSafety` retains the first proof's sentinel argument
and adds the paired-block composition. Source correctness is generalized to
arbitrary scratch by adapting the unchanged source proof's recipe.

[observed] Clean proof-module build: **9.63 s real, 13.35 s user, 2.80 s sys**,
227 Lake jobs including cached dependencies. Exactly 242 generated outputs
under `.lake/build/{lib/lean,ir}/Validator/Lower/Variant` were removed; original
Lower/Showcase/Arm64 caches stayed warm. The measured target was
`Validator.Lower.Variant.StepAxioms`, which imports every new proof module; the
executable-only checker was rebuilt afterward by `lake build`.

[observed] Final verification, from `validator/` unless marked repository root:

| Command | Result |
|---|---|
| `/usr/bin/time -p lake build Validator.Lower.Variant.StepAxioms` after the cleanup above | Pass; 9.63 s real, 227 jobs |
| `lake build` | Pass; 265 jobs |
| `lake env lean Validator/Lower/Variant/StepAxioms.lean` | Pass; all 62 public new theorems audited: 27 `{propext, Quot.sound}`, 35 `{propext, Classical.choice, Quot.sound}` |
| `lake exe arm64-tests` | Pass; 887 positive / 57 negative decode cases, 425 execution cases, 16,448 mask cases, zero failures |
| `python3 lower/check_image.py` | Pass; original 84 words, zero relocations |
| `python3 lower/check_image.py --variant --header /tmp/sc_lower_image.h` | Pass; all 159 variant words, zero relocations |
| `clang -O2 -Wall -Wextra -Werror -I/tmp lower/run_image.c -o /tmp/sc-lower2-native` | Pass |
| `/tmp/sc-lower2-native /tmp/sc-lower2-samples.txt` | Pass; 30,000 deterministic C-Spec/native cases, 374 shared samples, unchanged source/padding/output guards |
| `lake exe lower-check2 /tmp/sc-lower2-samples.txt` | Pass; 374 native/Arm64/Spec cases, 402,720 byte comparisons including all 636 image bytes |
| Python source-cap/whitespace/axiom-output assertions | Pass; all 22 new Lean modules under 1,500 lines; only standard axioms |
| `npm run check` (root) | Pass; 22/22 caps regressions, issue format, 127 LLP docs / 615 refs in 2,465 tracked files, zero errors, 3.55 s |
| `git diff --check` (root) | Pass |
| `git diff --quiet -- validator/Validator/Arm64 validator/Validator/Showcase validator/Validator/Lower` (root) | Pass; protected tracked sources unchanged |

[observed] Development verification also ran `clang -c -target
arm64-apple-macos lower/ident_step2.s`, `otool -t`, and `otool -r` (pass), and
`lake build Validator.Lower.Theorem Validator.Showcase.Variant.StepProof`
(pass, 168 jobs) to build initially absent upstream artifacts. `lake env lean
/tmp/sc-lower2-layout.lean` initially failed before that build, then passed,
reporting code lengths 17/37/33/69/14/11 and the two table integers.

[observed] Incremental `lake build` commands targeted `StepImage LayerExtra
StepSource`, `StepSource LayerExtra StepSegments`, `StepSegments`, `StepImagePaths
StepPrefixes StepSource`, `StepSafety StepImagePaths StepPrefixes`, `StepSafety
StepImagePaths`, `LayerAccess StepScanning`, `StepScanning`, `StepBlocks`,
`StepFunction`, `StepTheorem lower-check2`, `LayerLiteral`, `StepPool`, and
`StepAxioms lower-check2` (each module uses the prefix
`Validator.Lower.Variant.`). Final versions all pass. Intermediate failures
involved namespace syntax, finite-index bounds, selecting instruction cases,
unknown imports, one generated `166` versus `16` span typo, and simplification
of conditional records. One root-directory Lake invocation failed because the
Lake project is in `validator/`. Literal execution originally unfolded a large
functional state and timed out; abstract intermediate states removed the timeout.
A few shell-edit attempts used the wrong working directory and failed before
writing. No failed proof remains, and no admitted proof was retained.

[inferred] Decisions beyond the brief: keep the existing private ABI and adapt
it in the native wrapper (adding the required v7 clobber); emit 4-byte-aligned
pool words immediately after RET without 16-byte alignment padding; describe the
intended instruction list compositionally while retaining every encoded word as
a literal; derive pool values from word placement; separate executable-PC and
literal-read regions; conservatively charge both loops their full source fuel;
keep a small separate sample-replay executable; omit redundant per-block theorem
wrappers once the whole function theorem covers them; and use the conservative
file-level cost classification above.

[observed] New files: the 22 Lean modules listed above, this README, and
`../../../lower/ident_step2.s`. Existing files changed: `../../Lower.lean`,
`../../../lakefile.toml`, `../../../lower/check_image.py`, and
`../../../lower/run_image.c`. The checker preserves the original image mode;
the harness runs either generated header.

[observed] UTC checkpoints below were read using `date -u`, after the relevant
checks; they are recorded checkpoints rather than process-exit timestamps.
All are on 2026-10-24.

| Milestone | UTC |
|---|---|
| Start | 19:31:42 |
| Image + assembler/native cross-checks | 19:35:10 |
| LayerExtra checked | 19:37:54 |
| LayerAccess checked | 19:39:45 |
| Blocks and both loops checked | 19:40:04 |
| Function path theorem checked | 19:41:20 |
| Encoded fragment theorem + Spec composition + traced safety checked | 19:42:46 |
| LayerLiteral checked | 19:44:46 |
| Strengthened final theorems: pool values derived from image placement | 19:45:56 |
| Full build, replay, axiom audit, and Arm64 regression results recorded | 19:47:32 |
| Repository gate result recorded | 19:49:35 |

[inferred] **This word-level re-proof cost materially less wall time than the
first.** Start to the final, stronger entry-to-return theorems was 14m14s,
versus the supplied first-step baseline of about 72 minutes. The existing
instruction proofs and, just as importantly, the first proof's concrete
fetch/loop/frame/function recipes removed the discovery cost. The instruction
forms added by the fragment variant had already been proved in Lower.

[inferred] The line saving is much smaller: 1,484/1,711 = **86.7%** of the
first function-obligation size still appears as new variant files, and the new
layer adds 159 lines. This is evidence that reuse makes this particular word
re-proof faster; it does not establish cheap arbitrary machine-level search.
The separate fragment-level experiment's cost and the orchestrator's S1 decision
must be assessed alongside this word-level half. No runtime speed claim follows
from these correctness cross-checks.

[observed] Done against the brief: image, both whole-function theorems,
composition with `IdentStep2.correct`, explicit contract and literal placement,
step bound, prefix PC legality, SP preservation, traced access safety, assembler
comparison, native C-spec comparison, shared Lean replay, cost split and checking
time. There is no open proof obligation for the requested model-level result.
Hardware/model conformance, front-end correctness, the rest of the lexer, and
performance remain the pre-existing boundaries of the claim. No process gate,
external dependency, tracker, or LLP was added. The repository gate only inspects
tracked files; the orchestrator must rerun it after adding the new files.

[observed] End: **2026-10-24T19:50:48Z**, read using `date -u`; whole lane elapsed **19m06s**. Final forbidden-construct, new-file whitespace, changed-path, and result-log assertions passed. The full repository gate passed in 3.55 s; staging remains for the orchestrator.

[observed] Review fix round 1 removes the unused `Entry.codeSource` assumption
from both paths; image/output separation remains. The variant's private ABI may
write **x1, x5–x12; v0–v15, v24; NZCV; and the 16-byte output record**. v8–v15
are constant vectors. x1/x9 return cursor/flag; x0, x2–x4, SP and x30 are
preserved. This image does not write x24. The shared adapter declares v7 only
for this image and x24 only for the first image; its `BLR` separately clobbers
x30. See [the shared ABI and trusted-base notes](../README.md) and sources
`../../../lower/ident_step2.s`, `../../../lower/run_image.c`, `StepMachine.lean`,
and `StepTheorem.lean`.

[observed] The exact strengthened headline statements in namespace
`Validator.Lower.Variant` are (`StepTheorem.lean`):

```lean
theorem encoded_refines_fragment (a : Showcase.Spec.Args) (base ret : Addr) (s : Arm64.State)
    (h : Entry a base ret s) :
    ∃ k u t, k ≤ stepBound a ∧ Arm64.run k s = some u ∧ u.pc = ret ∧
      Showcase.exec (a.n+2) Showcase.IdentStep2.program (view s) = some t ∧
      view u = t ∧ u.sp = s.sp ∧ u.x 30 = s.x 30 ∧ LegalRun base ret s k ∧ MemorySafeRunWith a (literalRegion base) s k u

theorem encoded_refines_spec (a : Showcase.Spec.Args) (base ret : Addr) (s : Arm64.State)
    (h : Entry a base ret s) :
    ∃ k u, k ≤ stepBound a ∧ Arm64.run k s = some u ∧ u.pc = ret ∧
      observe u = Showcase.Spec.step s.mem a ∧
      Showcase.IdentStep2.run2 s.mem a = some (observe u) ∧ u.sp = s.sp ∧ u.x 30 = s.x 30 ∧ LegalRun base ret s k ∧ MemorySafeRunWith a (literalRegion base) s k u
```
