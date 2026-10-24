# S1 variant and timed re-proof

[observed] `IdentStep2.correct` proves the unchanged `Spec.Contract m a →
IdentStep2.run2 m a = some (Spec.step m a)`, including termination, cursor,
flag, and equality of the entire memory function. `IdentStep2.frame` imports
the existing output-frame theorem. `Spec.lean`, the original program, all
original proof files, and the original checker are unchanged. Sources:
`IdentStep2.lean`, `StepProof.lean`, and `git diff`.

[observed] The variant uses two `tbl` lookups indexed by low/high nibbles and
ANDs their outputs. The shared tables encode letters (bits 1/2), digits (4),
underscore (8), hyphen (16), space (32), and tab (64). Masks 15, 3, 16, 96,
and 11 select identifier base, lookahead letter, hyphen, whitespace, and
identifier entry respectively. There are no range comparisons in the variant's
classifiers, including entry. Source: `IdentStep2.lean` / `StepClassifier.lean`.

[observed] Each outer loop processes up to 32 bytes. It extracts one 64-bit
SHRN mask per block, skips the second block if the first stops, otherwise
combines the distances. Identifier lookahead uses adjacent loads plus EXT #1;
there is no load at cursor+1. The second block's lookahead makes the largest
read offset 47. `padded_pair_load_bound` checks this against the existing
64-byte padding/no-wrap contract. The interpreter still has total memory,
without a traced access-safety theorem. Sources: `IdentStep2.lean`,
`StepPair.lean`, `StepDistance.lean`, and `Fragment.lean`.

[inferred] Implementation choices beyond the brief: one shared flag table
pair; first-block early exit instead of a packed 32-byte mask; unchanged
`n+2` fuel rather than a tighter bound; a table-driven entry test using UMOV
and CSEL; the original output emitter and register ABI. No runtime speed
claim follows from these choices.

[observed] The independently commit-ready layer change is the 18 added lines
in `../Fragment.lean` plus `LayerOps.lean`. It adds only helpers, constructors,
and new evaluator cases; existing cases and proof sources stay unchanged.
Intended Arm64 lowering is USHR per byte (MOV for shift zero), EXT, UMOV
Wd,Va.B[index] with zero extension, and LDR Q from an image literal for vector
constants. The constant is an IR literal, not an extra input-memory assumption.
Machine-word refinement must later validate the literal and the instructions.

[observed] Physical Lean lines, including comments/blank lines (`wc -l`):

| Category | File | Lines |
|---|---|---:|
| New layer | Fragment additions (158 → 176 total) | 18 |
| New layer | LayerOps.lean | 54 |
| Step obligations | StepClassifier.lean | 43 |
| Step obligations | StepBody.lean | 71 |
| Step obligations | StepDistance.lean | 48 |
| Step obligations | StepPair.lean | 61 |
| Step obligations | StepLoop.lean | 101 |
| Step obligations | StepProof.lean | 109 |
| Program | IdentStep2.lean | 64 |
| Executable evidence | Check2.lean | 84 |
| Import wrapper | Showcase.lean addition | 1 |

[observed] Totals: **72 new layer lines**, **433 variant step-obligation
lines**, 654 added Lean lines overall. The original baseline was 421 layer
lines and 454 step-obligation lines (`../README.md`). The lakefile adds four
lines for `showcase-check2`; this README is excluded from Lean counts.

[observed] Reuse accounting: the original layer files are reused, with existing lemma sources unchanged,
including SHRN/CTZ distance, scan endpoints, while-rule, and memory framing.
Of the first step's declarations, `Frame`/frame lemmas (BodyProof 18–26),
`emit_correct` (89–106), and the two spec frame proofs (SpecLemmas 12–30)
are directly reused unchanged: 46 physical declaration lines, including
intervening blanks. `SpecLemmas.lean` is imported unchanged as a 52-line
module; its old 17-byte bound is supplemented with the new 48-byte bound.

[observed] Adaptation versus rewriting: the old DistanceProof (38), LoopProof
(92), and StepProof (106) became 48/101/109 lines (258 total), retaining most
of their argument structure. Block execution and constants adapt the original
symbolic-execution recipe. The 43-line table classifier, the entry-test proof
inside StepBody, and the 61-line paired-block composition are new obligations.
These are artifact counts, not a claim that every adapted line was copied.
Sources: the corresponding first/variant files.

[observed] Verification commands and results, run from `validator/` unless
specified otherwise:

- `lake build Validator.Showcase.Variant.IdentStep2`: pass.
- `lake build Validator.Showcase.Variant.{LayerOps,StepClassifier,StepBody,StepDistance,StepPair,StepLoop,StepProof}`:
  each target run individually; all final runs pass. Development failures
  involved refolding `bits`, Fin/BitVec numeral normalization, an omitted
  lower bound in pair composition, binder order, and expansion of lookup
  branches in entry execution. The final entry uses CSEL, avoiding those
  whole-state execution branches. No failed obligation remains.
- `lake env lean /tmp/sc-variant-smoke.lean`: initial cheap evidence passed
  519 cases / 284,161 arena-byte comparisons before proof work. Its retained
  equivalent is `lake exe showcase-check2 --smoke`, also passing those counts.
- `/usr/bin/time -p lake exe showcase-check2`: initial pass 24,659 cases /
  15,085,232 arena-byte comparisons, 86.54 s; final program pass same counts,
  **83.77 s**, seed `0x51cafe`.
- `/usr/bin/time -p lake exe showcase-check`: original checker passed the
  same 24,659 cases / 15,085,232 comparisons, 81.32 s. An earlier development
  invocation temporarily used the variant before restoring Check.lean; the
  independent original-checker rerun is the reported baseline.
- `/usr/bin/time -p lake build Validator.Showcase.Variant.StepProof`:
  final clean proof-module build **4.77 s real / 4.98 s user / 0.76 s sys**.
  Exactly the seven new proof modules' 105 build artifacts (Lean, IR, object,
  and dylib artifacts) were deleted; program, Core, and all original modules
  stayed cached. An intermediate version measured 6.95 s. The original
  comparable proof-module measurement was 5.60 s (`../README.md`).
- `lake build Validator.Showcase` and `lake build`: pass; both original and
  variant proofs build together (final full build: 109 jobs).
- `lake env lean /tmp/sc-variant-axioms.lean`: pass; both correctness theorems,
  variant frame, vector_distance, and while_rule list only `propext`,
  `Classical.choice`, and `Quot.sound`. It also checks the requested theorem
  type explicitly. No sorry, custom axiom, native_decide, or bv_decide proof.
- Repository-root `npm run check`: pass; 22/22 caps regressions, issues pass,
  127 LLP documents / 499 refs, zero reference/metadata errors (3.69 s on the
  first run; final rerun recorded below). `git diff --check`: pass.

[observed] UTC milestones on 2026-10-24, recorded with `date -u` after builds
or runs. The final source-write timestamp is the file mtime rendered with
`date -u -r`; it is identified separately from build-completion timestamps.

| Milestone | UTC |
|---|---|
| Start | 18:15:16 |
| Initial variant program written and compiled | 18:17:23 |
| Initial differential smoke pass | 18:18:16 |
| Initial full differential pass | 18:19:17 |
| LayerOps first complete | 18:19:18 |
| StepClassifier first complete | 18:19:42 |
| StepBody first complete | 18:19:59 |
| StepDistance first complete | 18:20:50 |
| StepPair complete with final lower-bound premise | 18:22:30 |
| StepLoop first complete | 18:22:31 |
| First correct + frame theorem complete | 18:22:51 |
| Added 48-byte bounds lemma checked | 18:24:46 |
| Final table-entry program source written | 18:30:02 |
| Final StepBody complete | 18:30:24 |
| Final correct + frame theorem complete | 18:30:25 |
| Final differential smoke pass | 18:30:28 |
| Clean check of all seven final proof files; full build; axiom audit | 18:31:41 |
| Final full differential pass | 18:31:51 |

[inferred] **For the stop rule, this is about as much re-proof work as the
first, with useful but limited savings.** The initial vector-table variant theorem
was quick (7m35s), but completing table-based entry and its conservative
extension brought the final theorem to **15m09s** from start. The first
lane's theorem took 17m18s (17:48:29 → 18:05:47), and its reported whole-lane
cost was about 24 minutes. The new step obligations are still 95.4% of the
first's line count (433/454). Checking is slightly cheaper (4.77 vs 5.60 s),
and new generic investment is only 72 lines, but substantial composition
proofs are adapted again. This is evidence for retaining fixed proved
classification/scanning primitives and searching over their composition;
it does not establish that arbitrary variants re-prove cheaply.

[observed] Completed: the requested functional fragment theorem, meaningful
table/loop/lookahead changes, separate layer and step files, differential
checks before proof, unchanged first proof, and the cost measurements above.
Machine-word refinement, conformance of the four new operations, and native
performance are outside this lane and remain open. S1's larger theorem on
words is not established by this artifact. No files were staged or committed;
the repository gate sees tracked files only, so the orchestrator must rerun
it after adding these files.

[observed] Final repository gate completed at 2026-10-24T18:33:29Z: pass in
3.60 s, 22/22 caps tests, issue format pass, 127 LLP docs / 499 references,
zero errors. A direct Python line-count assertion also checked all nine new
Lean files against the 1,500-line cap, since the tracked-file gate cannot
cover newly untracked sources. `git diff --check` passed.

[observed] End: 2026-10-24T18:34:15Z (`date -u`); whole lane elapsed 1139 seconds.
