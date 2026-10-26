# Recipe cleanup: session 1

[inferred] Lane sc-s4recipe. Governing context is LLP 0002.003 §11.5,
§11.7 and §11.8, SEARCH.md and LOWERING.md. Foundation is empty. Frozen S2
IR, audited S3 sources, image and receipt stay intact. This requested report
records an experimental compiler and proof split, not an accepted artifact.

[observed] Start: `2026-10-25T23:25:30Z`. One-hour checkpoint is
`2026-10-26T00:25:30Z`; proof stop is `01:25:30Z`; hard deadline is
`01:55:30Z`. No subagents, index writes or commits are authorized.

## Design

[inferred] Design selected at `2026-10-25T23:27:28Z`: literal RHS operands
first, with no across-instruction cache. Estimates below are single-lane
minutes; speed estimates are hypotheses until measured.

| Priority / option | Local recipe or new facts | Affected proof rows | Speed evidence / estimate | Proof estimate |
|---|---|---|---|---:|
| 1 `literalOperands` | Expression-local: evaluate LHS in x0, materialize scalar literal RHS in x1; omit temporary store/move/reload | R3 expressions/binary, syntax extraction for R3 data/tests/call/return and R4 terminal; fresh R1 image | No isolated SEARCH measurement; estimate 3–10% over nozero-wide; removes three words per eligible binary occurrence | 45–90 expression kernel, 90–180 syntax and instances |
| 1b `atomicOperands`, final selection | Expression-local: extend direct-to-x1 leaves to locals and buffer lengths; prove preservation of the LHS in x0 | Same R3/R4 expression consumers and R1; no StateRel change | Observed 20.63–20.81% median paired saving; about 67–69% of the baseline-to-combined reduction | Local rows closed; remaining generic integration revised to 4–8 h |
| 2 immediate arithmetic/comparison RHS | Local emitter with literal representability guard; use ADD/SUB/CMP immediate | Binary operator semantics; same expression consumers and R1 | Part of cache only, no independent attribution; estimate another 1–3% | 45–90 |
| 3 dead expression recipes | Local only when the source value is syntactically unused and no required slot is removed; general prototype is liveness-based | Expression footprints, statement/call preparation; R1 | Included in cache; no measured isolated share | 90–180 |
| 4 within-block store/load forwarding | Cross-instruction: register still holds slot's value; invalidate on aliases, clobbers, calls and joins | New relation/certificate; R3 all data/control/call/return rows and R4 | Cache 18.634 ms vs widehomes 26.748 ms; combined 15.807 ms vs nozero-wide 23.443 ms. Bundled 30–33% saving, not forwarding alone | 180–360+ |
| Deferred branch threading | Cross-node control/label facts and located paths | R1 placement, R3 control/jumps, call/resume metadata, R4 | Branch-only 29.924 ms vs S3 30.015 ms: no credible independent benefit | No standalone allocation |
| Deferred call filtering | Liveness and callee clobber facts; changes suspended-register initialization invariant | R3 call-entry/resume, R4 ABI/entry | Calls 30.020 ms vs S3 30.015 ms: no independent benefit | No standalone allocation |

[observed] Speed sources: `showcase/SEARCH.md`, “Prototype measurements” and
“Price the proof”; mechanisms: `experiments/optimize.py:forward`, `dead`,
`branch_layout`, `calls`. SEARCH explicitly does not isolate constant/dead
shares. They must not be credited with the full cache gain.

[inferred] Keep existing expression/statement functions as the proved
incumbent and add a second explicit recipe emitter selected by
`LoweringOptions.literalOperands`. This avoids making all incumbent syntax
proofs depend on the experiment. The two emitters share home operations,
operators, allocation, resolver, layout, encoder and checked image boundary.
The generic R1 compilation assembly must refer to the selected program
builder; its existing nozeroWide instantiation remains definitionally equal.
This small proof-interface edit extends beyond the three named compiler
files. No representation invariant changes: `StateRel` and `HomeLaws` reuse
unchanged. Literal elision preserves the old depth rejection boundary.

[observed] Start revision is `c7a159f2` on `sc-s4recipe`. The earlier
R3-SPLIT.md and R4/R4-REPORT.md describe historical checkpoints; the current
Attempt.lean instantiates their subsequently closed rows. Their 15–47 minute
closures reused S3's source inversion, scalar operator, memory framing and
ABI lemmas through the defined-only representation. BindingRel still gives
canonical initialized eight-byte values for defined cells. Undefined homes
need no backing-byte fact, and suspended register slots retain their explicit
initialization invariant. Source: Relation.lean, R3/Representation.lean,
R3/Expressions.lean and the current R4/Terminal.lean.

[inferred] This option uses the same boundary relation. Its new local fact
is that the RHS leaf preserves x0 while producing its canonical value in x1.
It does not require a fact to survive a statement boundary. The omitted
evaluation slot at depth d has no postcondition requiring a value or newly
initialized bytes: ExpressionCorrect preserves older slots k < d and allows
effects in slots k ≥ d. The old binary proof's spill/reload argument must be
replaced locally; it cannot justify deleting a store and keeping its reload.

## Measured candidate and refinement target

[observed] The literal-only export at `23:29` removed only 81 words. Named
locals dominate this IR. Before any semantic proof, the design was extended
to `atomicOperands`: local and buffer-length RHS leaves go directly to x1.
This is still a local expression recipe; it introduces no cached fact about
earlier statements. Estimated total proof work is 180–360 lane-minutes,
including generic syntax transport and exact-instance regeneration.

[observed] Span-equal image milestone: `2026-10-25T23:30:21Z`. All 310 dev
files, the accepted concatenation and 32 projected goldens pass for the
configured baseline, literal-only, atomic and combined images against arm b.
The configured baseline is byte-identical to the prior homes export:
11,542 words / 46,168 bytes, SHA-256
`650cbfbd6c967fe8af445653fd79959b78503bbc6c10f6a9ef59df9e1557252c`.

[observed] Atomic image: 9,946 code words, 10,024 total words / 40,096 bytes,
SHA-256 `b742be3db0651fb600eb3388f7c99a142d9135f0294977ee420f8d94e2478b42`.
The compiler, not the disassembly prototype, produced these bytes. This is
13.24% fewer code words than nozeroWide. Literal-only has 11,383 code words.

[observed] Timing milestone: `2026-10-25T23:31:57Z`. Two independent sessions,
seven rotating rounds each, 50 iterations, five warmups, 28 successful runs
per session; every call consumes 1,451,061 bytes and produces 259,741 tokens,
zero refusals. All results are unofficial, shared Studio B, common harness.

| Image | Session 1 median ms | Session 2 median ms |
|---|---:|---:|
| Configured nozeroWide | 24.7470 | 24.5577 |
| Literal-only | 24.5296 | 24.4123 |
| Atomic operands | 19.4865 | 19.4962 |
| Combined prototype | 17.0953 | 16.9806 |

[observed] Session 1 paired atomic/baseline ratio is 0.79190, MAD 0.00128;
its 20.81% median paired saving clears max(3%, twice dispersion). Session 2
has ratio 0.793714, MAD 0.000965, a 20.63% paired saving. Literal-only is below the 3% floor and gets no
separate proof effort. Logs and full image/executable hashes are in ignored
`showcase/lexer/arm-d/experiments/raw/recipe-*`.

[inferred] This atomic slice realizes about 67–69% of the baseline-to-combined
time reduction in these sessions. That is a comparison of observed reductions,
not an additive attribution of the combined prototype's individual passes.

## Split, builds, milestones and remaining work

[inferred] The target is `Recipe.lexerImage`, the actual
`(compiler atomicWide).compile_with lexerS3 lexerAllocation` success branch.
`Recipe.lexer_encoded_refines_of_rows` proves exactly
`Rows atomicWide lexerS3 lexerAllocation Recipe.lexerImage →
 Refines lexerS3 Recipe.lexerImage.toArtifact`. It is a conditional theorem,
not a claim that all rows are inhabited. Every open goal is an explicit
named hypothesis; no `sorry` or new axiom is introduced.

[inferred] All names have prefix
`Validator.Lower.FragmentV1.S4Homes.Recipe`. Generic `Static options p
candidate image` contains successful configured compilation, source
validation, allocation identity/validity and placement, with no execution
premise. `ExpressionSlice` uses the actual `recipeExpression`, allocator
builder, gather/resolve functions, bounds and exact image intentions.
`ExpressionCorrect options p image` has precisely the old expression
postcondition: safe located segment, correct x0 and end PC, preserved DataRel,
evaluation footprint and all older temporary slots/initialization bits.

| Named row | Precise goal (definitions in Contracts/Assembly) | Remaining estimate |
|---|---|---:|
| R1 | `(compiler atomicWide).compile_with lexerS3 lexerAllocation = .ok Recipe.lexerImage` | **closed**, `00:53:27Z` |
| E-home | `defined_home_operand`: a defined BindingRel cell has a matching home whose direct-to-x1 code is safe and returns `valueBits value`; `homeOperand_preserves_left` preserves x0 | **closed** |
| E-literal | Compact literal RHS materialization preserves x0 and returns its bits in x1; append the already proved `binaryAction` | **closed** |
| E-length | Direct-to-x1 descriptor/constant length code, initialized descriptor, x0 preserved | **closed** |
| E-syntax | Exact binary emitter equations and recursive slice framing for the selected atomic recipes | 20–40 min |
| E-composition | `ExpressionCorrect atomicWide p image`, from generic Static and HomeLaws; reuse old arithmetic and nonbinary induction cases | 35–70 min |
| R3 callEntry | `R3.CallEntryCorrect p image` | 20–40 min syntax port |
| R3 explicitReturn | `R3.ExplicitReturnCorrect p image` | 15–30 min syntax port |
| R3 implicitReturn | `R3.ImplicitReturnCorrect p image` | 10–20 min syntax port |
| R3 returnResume | `R3.ReturnResumeCorrect p image` | 20–40 min syntax port |
| R3 data | `R3.DataSteps p image` | 20–40 min syntax port |
| R3 fallthrough | `R3.FallthroughSteps p image` | 10–20 min syntax port |
| R3 loopExit | `R3.LoopExitSteps p image` | 15–30 min syntax port |
| R3 jumps | `R3.JumpSteps p image` | 10–20 min syntax port |
| R3 structural | `R3.StructuralSteps p image` | 10–20 min syntax port |
| R3 tests | `R3.TestSteps p image` | 15–30 min syntax port |
| R3 unsupported | `R3.UnsupportedSteps p image` | **closed**; instantiated automatically in the concrete headline |
| R4 ingress syntax | `Nonempty (R4.EntrySyntax p candidate image)` | 20–35 min; raw ingress semantics **closed** over this witness |
| R4 terminal | `TerminalCorrect p image`, including safe result stores and ABI completion | 25–45 min syntax port |

[inferred] Syntax-port estimates overlap a common 60–120 minute extraction
layer and must not be summed. Existing semantic row predicates in
`R3/Contracts.lean` are option-independent and reused verbatim. Existing row
implementations hard-code nozeroWide compilation or the original builder;
they cannot simply be applied to the new image. The open row names expose
this transport work instead of assuming a legacy certificate.

[observed] Call entry, explicit return, data, loop exit, tests and terminal
rows are functions from the new `ExpressionCorrect` row to the listed
conclusion. The checked assembly supplies `rows.expressions` to each.
Implicit return, resume, fallthrough, jumps and structural rows have no such
expression premise. Unsupported is discharged by the closed theorem in the
concrete headline, rather than remaining an open record field.

[observed] Unchanged reuse: HomeLaws and StateRel, R3's
`frame_steps_of_cases`, `statement_steps_of_cases`, `step_simulates_of_cases`,
Attempt's `finite_run`, `with_memory`, source completion, universal coverage,
raw refinement and ABI assembly. Static checker, encoder roundtrip and
placement soundness already quantify over all options. R1's generic
`compileWith_from_raw` is generalized only from the old builder to
`configuredProgram`; the old instantiation remains definitionally identical.

[inferred] R1 reuses the homes bounded-snapshot architecture: one function,
label-map extension, resolution unit or 512-word encoding block per module.
Small executable proof templates live under `Recipe/R1`; no generated
literal bulk is tracked. Kernel equalities, not native evaluation, certify
the quoted candidates. Native evaluation constructs candidate data only.

## One-hour checkpoint

[observed] `date -u`: `2026-10-26T00:25:39Z`, 60 minutes 9 seconds from
start. The design, configured compiler, dev/golden equality and two timing
sessions are complete. The incumbent rebuilt successfully at 4,614 jobs;
its direct axiom report is exactly `propext`, `Classical.choice`, `Quot.sound`.
The generic recipe assembly built at `00:17:00Z`. A `00:21:46Z` audit checked
69 imported recipe theorem closures with zero admissions or extra axioms.

[observed] Closed: generic Static extraction; option erasure for home
reads/writes, buffer parts and expression types; exact nozeroWide dispatch;
E-home value/safety and x0 preservation; memory/SP/vector/initialization and
DataRel framing; E-literal and E-home composition with every existing binary
operator suffix; source-correct implicit/descriptor length operands; four
actual emitter equations and the depth rejection law; the complete R3
unsupported-lane transition row. Closed-row modules and timestamps follow.

| Closed row / helper group | Module | UTC |
|---|---|---|
| Option erasure / incumbent dispatch | `Recipe/Transport.lean` | `00:17:29Z` |
| E-home canonical value, safety, LHS preservation | `Recipe/HomeOperand.lean` | `00:17:30Z` |
| E-home complete storage/data frame | `Recipe/HomeFrame.lean` | `00:17:30Z` |
| E-literal / E-home binary operator composition | `Recipe/BinaryOperand.lean` | `00:17:31Z` |
| E-length source identity, safety, LHS preservation | `Recipe/LengthInputs.lean`, `Recipe/LengthOperand.lean` | `00:18:57Z` |
| E-syntax atomic equations / depth rejection | `Recipe/OperandSyntax.lean` | `00:20:30Z` |
| R3 unsupported transitions | `Recipe/Functions.lean`, `Recipe/Resolution.lean`, `Recipe/LaneFree.lean`, `Recipe/Unsupported.lean` | `00:20:34Z` |

[observed] Open: concrete R1 compilation and the concrete headline assembly
(kernel replay is running; 17/18 lowered-function snapshots have passed);
the full recursive ExpressionCorrect row, including shared-label slice
framing, fallback binary composition and source-type lookup transport;
R3 call/return/data/control syntax ports; R4 raw entry and terminal syntax
ports. Atomic emitter equations are closed, but the entire E-syntax row's
recursive framing is not. No unconditional recipe refinement is proved.

[inferred] Revised remaining generic proof estimate: **4–8 lane-hours**,
with roughly factor-two uncertainty and overlapping common syntax work.
The concrete kernel checks should finish within this session, followed by
the final builds/audits/report. The baseline replay alone ran approximately
`23:36:44Z–00:15:53Z` (39 minutes), showing material checking latency even
though its words and theorem are unchanged. That cost is separate from
semantic proof effort. Source coupling to the original builder, rather than
new arithmetic facts, is the outstanding reusable-layer work.

[observed] The foreground serial driver records each newly launched Lake PID,
observes only its children, and samples resident memory with libproc. Its
recorded peak so far is 14.423 GiB; it interrupts an owned child above
40,000,000,000 bytes. No memory interruption occurred. `ps` is denied by the
sandbox. The earlier baseline build used sequential per-module invocations;
no detached process, raw monitor script, clean or cache removal was used.

## Further closed reuse after the checkpoint

[observed] `2026-10-26T00:33:35Z`: `Recipe/CompilerFacts.lean` generalizes the
existing checked-image inversion and entry/no-lane guards over every option.
`Recipe/Ingress.lean:boundary_static` derives the unchanged `R4.Static`
record from successful configured compilation. Unlike R3.Static, this R4
record contains only validation, allocation, placement and no-lane facts;
it does not hard-code a compiler equation.

[observed] `ingress_of_syntax` reuses the existing preparation prefix,
parameter bindings, descriptors, saved host/link values and
`entry_stateRel_of_private` unchanged. Its exact signature is the old
IngressCorrect statement, preceded by successful `(compiler options)`
compilation and `Nonempty (R4.EntrySyntax p candidate image)`. The latter is
pure syntax: actual instruction prefix, root-node identity/offset and the
validated entry-home/parameter lookups; no execution premise.

[observed] `2026-10-26T00:35:00Z`: the assembly rebuilt using that pure entry
syntax row. This removes raw ingress semantics from the outstanding proof
work. The compiler's EntrySyntax extraction is still open. The final
concrete headline also supplies the closed R3 unsupported row itself.

## Final result and exact statements

[observed] `2026-10-26T00:53:27Z`: R1 and the concrete conditional headline
build (4,734 jobs). Proof additions stopped at this milestone, before the
two-hour proof stop. No two-hour checkpoint was reached.

```lean
Recipe.lexer_compiles :
  (compiler atomicWide).compile_with lexerS3 lexerAllocation =
    .ok Recipe.lexerImage

Recipe.lexer_encoded_refines_of_rows
  (rows : Recipe.Rows atomicWide lexerS3 lexerAllocation Recipe.lexerImage) :
  Refines lexerS3 Recipe.lexerImage.toArtifact
```

[observed] The new image remains **unproved as an unconditional refinement**.
The record has thirteen open fields: expressions; call entry; explicit and
implicit return; return resumption; data; fallthrough; loop exit; jumps;
structural control; tests; pure entry syntax; terminal completion. Expression
consumers take the expression row as a premise. Their exact quantified
statements are in Recipe/Contracts.lean, Recipe/Assembly.lean and the reused
R3/Contracts.lean definitions. No run premise is hidden in Static. All local
helpers, exact compilation and assemblies are admission-free. The incumbent
is still the unconditional `S4Homes.lexer_encoded_refines`.

[observed] A final audit checked **517 recipe theorem closures**, including
private helpers, with zero admissions or extra axioms. The axiom sets of
`S4Homes.lexer_encoded_refines`, `Recipe.lexer_compiles` and
`Recipe.lexer_encoded_refines_of_rows` are exactly:
`propext`, `Classical.choice`, `Quot.sound`. No sorry, added axiom,
native_decide, kernel bypass or project implementation override was added.

[observed] Complete deployment equality: the compiler-bound recipe image
equals all 40,096 bytes of the timed atomic export, including the pool and
padding. The proved homes export equals all 46,168 bytes of the timed
baseline. Thus the timings identify the images these compilation theorems
bind; they do not turn the conditional recipe theorem into an accepted
refinement or create a receipt.

## Files

[observed] Four existing files changed:

- `S4Homes/Symbolic.lean`: two default-off option fields, literalWide and
  atomicWide, separate generic recipe expression emitter; nozeroWide is an
  abbreviation to preserve the original simplifier interface.
- `S4Homes/Statements.lean`: recipe argument/call/statement/function builders
  sharing existing physical actions; a reducible direct Boolean dispatcher.
- `S4Homes/Compiler.lean`: select configuredProgram before the unchanged
  layout/check/encode pipeline.
- `S4Homes/R1/CompilerProof.lean`: two generic premises now name the selected
  program builder; the incumbent instantiation is definitionally unchanged.

[observed] New: this report and **129 Lean sources / 4,090 lines**, maximum
174 lines per file. `Recipe/R1/` contains 110 bounded exact-instance modules
(18 function snapshots, 18 label extensions, bounded resolution units,
20 encoding blocks, data/assembly/bridge helpers). The other 19 modules are:

`Assembly`, `BinaryOperand`, `CheckImage`, `CompilerFacts`, `Contracts`,
`Export`, `Functions`, `Headline`, `HomeFrame`, `HomeOperand`, `Image`,
`Ingress`, `LaneFree`, `LengthInputs`, `LengthOperand`, `OperandSyntax`,
`Resolution`, `Transport`, `Unsupported`, all under `S4Homes/Recipe/`.

[observed] R1 reuses the unchanged root/function-order/no-lane facts and the
generic gather/resolve/mapM/layout composition helpers via explicit aliases.
Allocation planning/checking, source contracts, encoded instruction laws and
placement checking remain shared. No generated literal bulk, frozen IR, S3
source, receipt, default image, lakefile or tracker was changed. Generated
assemblies, binaries, manifests and logs are under ignored experiments/raw/.

## Verification commands and results

[observed] Commands ran from the repo root unless noted. `V` means
`validator-s4homes/`, `E` means `showcase/lexer/arm-d/experiments/`, and `R`
means `E/raw/`. Every Lean/Lake command used `LEAN_NUM_THREADS=1` in the
foreground; no clean was run. The raw serial driver invokes
`lake --log-level=error build MODULE` once per new/changed module, in import
order. Every exact per-module invocation/result is in
`R/recipe-serial-build.log`; owned PID, memory and completion records are in
`R/recipe-build-records.jsonl`.

| Command | Result |
|---|---|
| `lake build S4Homes.Compiler S4Homes.R1.CompilerProof` in V, followed by targeted compiler/compatibility checks | Pass; initial 497-job build, final generic option checks retained |
| `lake env lean --run S4Homes/Recipe/Export.lean .. [baseline|atomic]` in V; omit mode for literal | Pass; baseline 11,542, literal 11,461, atomic 10,024 total words |
| `EXPERIMENT_ASM=... RUSTFLAGS='-C target-cpu=native' cargo build --release --manifest-path E/Cargo.toml`, for three exports | Three successful builds; copied to `R/bins/recipe-{baseline,literal,atomic}` |
| `node showcase/lexer/bench/same-spans.mjs R/bins/{arm-b,recipe-baseline,recipe-literal,recipe-atomic,combined}` | 310 dev files, five arms, zero differing files / failures |
| Same command with `--input showcase/lexer/bench/raw/dev-accepted.cat` | One accepted concatenation, five arms, zero differences / failures |
| Each of the four candidate/control binaries with `--goldens ladder/02-lexer/fixtures` | 32/32 projected goldens each; 128 checks pass |
| `node showcase/lexer/bench/run.mjs ... --input .../dev-accepted.cat --rounds 7 --iters 50 --warmup 5 --unofficial --out R/recipe-timing-{1,2}.jsonl`, reversing initial arm order between sessions | Two independent rotating sessions, 56 successful driver runs, zero failures; table above |
| `python3 R/recipe_build.py S4Homes.Attempt S4Homes.Recipe.Assembly S4Homes.Recipe.R1.Compilation`, then targeted row roots and `S4Homes.Recipe.Headline` | Pass after the corrections below; all new proof modules directly checked; headline 4,734 jobs |
| `lake env lean ../showcase/lexer/arm-d/experiments/raw/recipe-partial-audit.lean` in V | Pass: 69 closures, zero admissions / extra axioms |
| `lake env lean ../showcase/lexer/arm-d/experiments/raw/recipe-audit.lean` in V | Pass: 517 closures, zero admissions / extra axioms; three headline/compiler axiom sets exactly standard |
| `lake env lean --run S4Homes/Recipe/CheckImage.lean` in V | Pass: exact 40,096-byte measured-image equality |
| `lake env lean --run S4Homes/R1/Export.lean ../showcase/lexer/arm-d/experiments/raw/recipe-baseline-kernel` in V; Python byte equality | Pass: actual homes image equals checked snapshot and timed baseline, 11,542 words / 46,168 bytes |
| Default `lake build` in V | Pass: 4,614 jobs; old headline prints only the three standard axioms |
| Default `lake build` in `validator/` | Pass: 4,394 jobs; exact admission audit 0; 26,632 reachable declarations, no overrides; 127 owned declarations without admissions/added axioms; 1,501 kernel-source files checked |
| `python3 -I showcase/lexer/arm-d/check_literal.py` | Pass: unchanged 17,785 words / 71,140 bytes; SHA-256 `af972a8a11b41b749a3e1d48ffbc914c55ba2e3758b9de1dc07544c9f3bee9f9` |
| `npm run check` | Pass: 22/22 cap regressions, issue formatting, 127 LLP docs / 2,737 refs / 4,751 tracked files; zero errors / unchecked; 4.69 s |
| `git diff --check`; `git diff --exit-code -- validator showcase/lexer/fragment/ir`; separate new-source cap/whitespace check | Pass; frozen trees unchanged; all 129 new Lean files under cap, zero whitespace errors |

[observed] Verification corrections: the initial dispatcher did not simplify
through the old explicit-transparency syntax proofs; a direct Boolean match
and reducible nozeroWide/configuredProgram solved that without editing those
proofs. New-module fixes were namespace qualification, an unavailable unused
simp lemma, explicit hidden-PC erasure for the descriptor base, two redundant
rfl steps, a missing rfl for the depth-rejection bind, and absolute R1 alias
qualification. The temporary audit needed a Nat annotation on its counter.
All final commands above pass; no goal was replaced with an admission.

[observed] Peak resident memory recorded by the monitored foreground runs is
**23.683 GiB** (both sampled and OS child maximum), below the stop threshold;
no memory interruption occurred. No detached child, raw monitor, remote
command, subagent, staging, commit, stash, checkout/reset or push was used.

[observed] `npm run check` sees tracked files only. Lane rules forbid staging;
the orchestrator must add the new files and rerun the gate. They were directly
kernel-checked and separately checked for source cap and whitespace here.

## Decisions beyond the brief and remaining work

[inferred] Choices: reject literal-only as a separate proof target after its
sub-3% result and broaden to local/length atomic operands; keep a parallel
emitter to preserve the incumbent proof API; make the small extra R1 proof
interface edit; use explicit row hypotheses instead of sorry bodies; use two
seven-round sessions; retain bounded snapshot units; separate the reusable
R4 ingress semantics from pure syntax extraction. These are lane decisions,
not human ratifications.

[inferred] Remaining: recursive expression induction/framing over the new
builder; shared syntax extraction and the ten R3 consumer rows; the pure R4
entry witness and terminal row; then unconditional whole-lexer refinement,
admission/word deployment checks and official Studio A timing. Estimate
remains 4–8 lane-hours with overlapping syntax work and factor-two
uncertainty. No forwarding, immediate operator, general dead-recipe,
branch-threading, call-filtering or shared-register proof was attempted.
Held-out inputs remain sealed. This is the requested reusable checkpoint,
not S4 completion or an accepted faster incumbent.

## End

[observed] Final verification complete by `2026-10-26T01:04:10Z`.
**End/handoff (`date -u`): `2026-10-26T01:14:22Z`**, 108 minutes 52 seconds
from start, inside the 2.5-hour deadline. Proof additions stopped at
`00:53:27Z`; the two-hour proof stop was not reached. All final checks pass.
No commit or index mutation was made. The thirteen open fields and the
4–8 lane-hour remaining estimate are the handoff, not an accepted image.
