# V2FIN: unconditional V2 headlines

[observed] Both requested canonical headlines are proved with no hypotheses:

```lean
S4V2R.V2.lexer_shape_recipe_refines :
  Refines lexerS3 shapeRecipeImage.toArtifact
S4Shape.V2.lexer_shape_refines :
  Refines lexerS3 shapeImage.toArtifact
```

[observed] The default recipe-package build passes. Its exact admission audit
reports **0**, both statement pins are unconditional, and the two headline
axiom reports are exactly `[propext, Classical.choice, Quot.sound]`.
No root Legacy interface, root refutation, or project `Subrows` declaration
occurs in either headline's kernel dependency cone. Receipts are untouched.

## Context and constraints

[observed] Scope: the six root-call consumers, their common execution contracts,
the root assembly, the base and recipe headline wrappers, and existing audits.
Foundation is empty. Governing current/Draft context is
[LLP 0000](../llp/0000-fire.explainer.md),
[LLP 0002.003 §11.5](../llp/0002.003-validated-native-backend.rfc.md#115-for-ccheever),
[§11.7](../llp/0002.003-validated-native-backend.rfc.md#117-s3-the-generic-verified-lowering-proved),
and [§11.8](../llp/0002.003-validated-native-backend.rfc.md#118-s4-the-route).
The relevant one-hop research record is
[LLP 0002.003.001 §3](../llp/0002.003.001-s4-search-record.research.md#3-how-v2s-semantic-rows-are-proved-decision-10-and-the-method-panel).

[inferred] The lane brief supplies the assembly direction; it is an
orchestrator instruction, not a newly confirmed human design decision.
Frozen S2 IR, canonical `Refines`, S3, entry/frame/layout contracts, and public
memory/trace requirements remain the binding boundary. This uses decision 11's
single joint root replay for both root fields. No policy hand-off is needed;
the requested notes record the completed implementation.

## Root repair

[observed] `RootJoint.Canonical.rows_of_direct_calls` consumes
`CallsDirect.Rows`. The existing `direct_rows` closes all six members.
`root_progress` and `root_memory` now supply the two root fields without any
call-interface premise. The actual replacements are:

| Consumer | Direct execution proposition / implementation |
| --- | --- |
| `Physical.trim_call` and `trim_normal` | `Physical.TrimCalls`, supplied by `Physical.trim_direct`; extract the unchanged `TrimPost`, prefixes, effects and continuations |
| `SnapshotCopy.Declaration.call_pair` | direct `Declaration.Calls`, supplied by `declaration_direct` |
| `SnapshotCopy.Declaration.emit_call` | direct `Declaration.EmitCalls`, supplied by `CallsEmitFamilies.declaration_emit` |
| `Indentation.Scan.call_pair` | direct `Scan.Calls`, supplied by `direct_scan_calls`; retain `ScanRefines` |
| `Indentation.PushEmit.replay` | direct `PushEmit.Calls`, supplied by `push_emit`; `PushStage` passes both `codesF` and `codesV` |
| `Indentation.Dedent.call_replay` | direct `Dedent.Calls`, supplied by `dedent_emit` |

[observed] Declaration emit, push emit, and dedent emit consumers no longer take
`EmitRefines`. The higher stage interfaces retain their existing helper
arguments where their assembly signatures already provide them. The existing
postconditions and actual source/target execution obligations are preserved.
`CallsDirect` aliases the shared lower consumer contracts rather than defining
six duplicate propositions.

[observed] `DirectContract` shares the resumed execution result below producers
and consumers. `VariantPathContract` contains the actual path definition and
its lemmas. `VariantPath` retains the existing indentation syntax import
boundary. This removes the declaration-emission/indentation import cycle.
`TrimPost`, declaration `CallPost`/`EmitPost`, and scan `CallPost` remain below
the concrete direct producers in their generic contract/consumer modules;
none imports the concrete call proofs. No `CellMap` rule is weakened.

[observed] `RootJoint.Legacy` preserves all six original prepared-call
propositions and `Legacy.Subrows`. The refutation is now
`RootJoint.Legacy.no_subrows : ¬ Legacy.Subrows`, together with the trim
refutation and input-conditional versions. `CallsObstruction` imports this
isolated Legacy module instead of Canonical. `CallsInput` builds and its
refutations have only standard axioms. None of those four modules is imported
by either headline.

## Headline and pin assembly

[observed] `S4Shape.V2.semantic_rows` closes the three scan fields with
`fun _ _ => ScanJoint.Sites.scan_progress/scan_values/scan_memory` and the two
root fields with `RootJoint.root_progress/root_memory`. The base headline
applies `lexer_shape_refines_of_rows` to these exact rows. The recipe headline
applies `lexer_shape_recipe_refines_of_rows` to the same rows.

[observed] `StatementPins` now imports the V2 headline and pins
`(V2.lexer_shape_recipe_refines, shapeConclusion)`. The V2-lite pin remains
unconditional. Obsolete private conditional-type builders were removed; the
existing regressions reject an added premise and changed program/image
constants. `S4V2R.Axioms` prints both new headlines, audits the base headline
alongside the recipe headline, and includes the new recipe module in its owned
module check. The base package's existing audit now checks the closed headline,
semantic bundle, direct root bundle and both root fields.

## Verification

[observed] All Lean invocations are foreground and serial at the lane level,
with `LEAN_NUM_THREADS=1` and `-M 30000` (the package default or the direct
command flag). The sandbox denied `ps`, so no live RSS measurement is claimed.
No memory-cap failure occurred. No detached job, subagent, remote command,
held-out input, timing run, staging or commit was used.

[observed] The new worktree had a sparse cache. The first cold dependency build
was interrupted. Warm `.lake/build` artifacts were copied into this worktree
from `sc-s4sp`, `sc-s4croot`, and `sc-s4cscan`. The three source-audit helper
artifacts were invalidated and re-elaborated, because their definitions capture
an absolute repository path. The successful gate therefore checks this
worktree's sources. No source audit exemption or receipt file was changed.

| Working directory | Verification command | Result |
| --- | --- | --- |
| `validator-s4shape` | `LEAN_NUM_THREADS=1 lake build S4Shape.V2.RootJoint.Canonical --log-level=error` | Pass; 5,140 jobs |
| `validator-s4shape` | `LEAN_NUM_THREADS=1 lake env lean -M 30000 S4Shape/V2/RootJoint/Canonical.lean` | Pass; eight axiom reports, standard axioms only |
| `validator-s4shape` | `LEAN_NUM_THREADS=1 lake build S4Shape.V2.Headline --log-level=error` | Pass; 5,423 jobs |
| `validator-s4v2r` | `LEAN_NUM_THREADS=1 lake build S4V2R.V2.Headline --log-level=error` | Pass; 6,324 jobs |
| `validator-s4v2r` | `LEAN_NUM_THREADS=1 lake env lean -M 30000 /tmp/sc-s4v2fin-cones.lean` | Pass; full declaration-cone traversal, premise checks and six central axiom reports |
| `validator-s4shape` | `LEAN_NUM_THREADS=1 lake build S4Shape.V2.RootJoint.CallsInput --log-level=error` | Pass; 4,847 jobs; preserved Legacy counterexample |
| `validator-s4v2r` | `LEAN_NUM_THREADS=1 lake build --log-level=error` | Pass; 6,502 jobs; exact admissions 0; 43,544 reachable declarations without project overrides; 101 owned declarations; 3,863 kernel-audited sources |
| `validator-s4shape` | `LEAN_NUM_THREADS=1 lake build --log-level=error` | Pass; 5,465 jobs; 84 result cones and 27 encoding blocks, zero admissions |
| `validator` | `LEAN_NUM_THREADS=1 lake build --log-level=error` | Pass; 4,394 jobs; exact admissions 0; 26,632 reachable declarations without project overrides; 127 owned declarations; 1,501 kernel-audited sources |
| repository | `python3 /tmp/sc-s4v2fin-source-closure.py` | Pass; 3,330 project source modules; complete Legacy/Subrows grep below |
| repository | `python3 /tmp/sc-s4v2fin-notes.py` | Pass; every one of 85 printed axiom lists is a subset of the permitted three |
| repository | inline Python changed/new-source inventory | Pass; 25 Lean modules, largest 242 lines; receipt source changes 0 |
| repository | `git diff --check` and protected-source diff | Pass; whitespace clean; frozen IR, S3, homes and image source directories unchanged |
| repository | `npm run check` | Pass; 7 caps categories, 22/22 regression tests, issue format, 128 LLP docs / 4,503 refs / 6,440 files; 0 errors / unchecked refs; 7.39 s |

[observed] Intermediate checks caught a trim-name substitution typo, a missing
lower path import, the import cycle fixed by the path-contract split, a push
code-field binder placed at the wrong occurrence, and a sibling qualification
in the isolated Legacy copy. All were repaired before the successful builds.
Two initial build commands used the repository root and reported no lakefile.
The temporary cone audit initially classified private `Std.Legacy.Range`
lemmas as project Legacy; its standard-library classification was corrected.
The temporary source inventory initially matched the existing restored-audit
`warn.sorry` setting; its no-added-admissions check was narrowed to added lines
and new modules, and passed. No failed command is counted as passing, and no
admission was added to repair any failure.

## Legacy/Subrows reachability audit

[observed] The temporary source audit recursively resolves imports from both
headline modules over all six local source roots, then invokes
`rg -n -e Legacy -e Subrows` on every reachable project source file.
It finds 147 matching source lines: 144 uses of `Std.Legacy.Range`, and these
three separate scan-color bundle references:

- `S4Shape/V2/ScanJoint/ColorClosed.lean:79`: `Remaining.subrows` returns `Subrows`.
- `S4Shape/V2/ScanJoint/ColorJoin.lean:60`: the scan-color `Subrows` declaration.
- `S4Shape/V2/ScanJoint/ColorJoin.lean:65`: its `Subrows.rows` projection.

[observed] The scan-color bundle is distinct from the refuted root interface.
The full declaration audit independently traverses kernel-checked declaration
types, bodies (including opaque values), and inductive constructors from each
actual headline. It finds 37,161 declarations for the recipe headline and
36,006 for the base headline. Neither cone contains **any project `Legacy`,
`Subrows`, `no_subrows`, or `no_trimCalls` declaration**, including the separate
scan-color bundle. The only Legacy names are standard-library range operations
and their private supporting lemmas. Thus the source grep's extra scan-color
module imports do not contribute that bundle to either proof.

[observed] Both source closures exclude `RootJoint.Legacy`, `CallsObstruction`,
`CallsCounterexample`, and `CallsInput`. The complete grep result is in the
appendix; no matching project source line has been omitted.

## All printed axiom reports

[observed] The following 85 outputs are extracted from successful Lake build
traces for every changed/new module that contains `#print axioms`, plus the
unchanged `CallsClosed` and `SitesClosed` interfaces and the fresh S3 audit. Repeated declarations
represent separate print commands. Every list is a subset of the standard
three; both headlines, both root fields, `direct_rows` and the closed semantic
bundle use exactly all three.

| Declaration | Exact axiom list |
| --- | --- |
| `S4Shape.V2.lexer_shape_refines` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.lexer_shape_refines_of_rows` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.emit_refines` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.ident_refines` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.allocation_fits` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.shape_compatible` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.shape_coverage` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.shape_placement` | `propext, Classical.choice, Quot.sound` |
| `Validator.S3.lexer_encoded_refines` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.Legacy.no_trimCalls_of_input` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.Legacy.no_subrows_of_input` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.CallsDirect.rows_of_scan` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.CallsEmitFamilies.declaration_emit` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.CallsEmitFamilies.push_emit` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.CallsEmitFamilies.dedent_emit` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.CallsInput.contract` | `propext, Quot.sound` |
| `S4Shape.V2.RootJoint.Legacy.no_trimCalls` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.Legacy.no_subrows` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.prepared_root_caller_bound` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.prepared_counter` | `propext, Quot.sound` |
| `S4Shape.V2.RootJoint.trimmed_caller_bound` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.no_v2_prepared_lookups` | `propext` |
| `S4Shape.V2.RootJoint.root_progress` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.root_memory` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.semantic_rows_of_joint` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.canonical_refines_of_joint` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.rows_of_direct_calls` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.rootProgress_of_direct_calls` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.rootMemory_of_direct_calls` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.canonical_of_direct_calls` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.SnapshotCopy.Declaration.call_pair` | `propext, Quot.sound` |
| `S4Shape.V2.RootJoint.SnapshotCopy.Declaration.emit_call` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.Indentation.Dedent.body_replay` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.Indentation.Dedent.call_replay` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.SnapshotCopy.Declaration.fallback_pair` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.Physical.trim_normal` | `propext, Quot.sound` |
| `S4Shape.V2.RootJoint.Indentation.PushEmit.replay` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.Indentation.push_replay` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.Indentation.Scan.call_pair` | `propext, Quot.sound` |
| `S4Shape.V2.RootJoint.Physical.trim_call` | `propext, Quot.sound` |
| `S4V2R.V2.lexer_shape_recipe_refines_of_rows` | `propext, Classical.choice, Quot.sound` |
| `S4V2R.V2.lexer_shape_recipe_refines` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.lexer_shape_refines` | `propext, Classical.choice, Quot.sound` |
| `S4V2R.V2.shapeRecipeImage_words_literal` | `propext, Classical.choice, Quot.sound` |
| `S4V2R.Lite.lexer_lite_recipe_refines_of_rows` | `propext, Classical.choice, Quot.sound` |
| `S4V2R.Lite.lexer_lite_recipe_refines` | `propext, Classical.choice, Quot.sound` |
| `S4V2R.Lite.liteRecipeImage_words_literal` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.semantic_rows` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.lexer_shape_refines` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.VariantPath.trans` | `propext, Quot.sound` |
| `S4V2R.V2.lexer_shape_recipe_refines` | `propext, Classical.choice, Quot.sound` |
| `Validator.Showcase.FragmentV1.Lexer.helper_summaries` | `propext, Classical.choice, Quot.sound` |
| `Validator.S3.entry_start` | `propext, Quot.sound` |
| `Validator.S3.source_completion` | `propext, Classical.choice, Quot.sound` |
| `Validator.S3.input_contract_of_regions` | `propext, Classical.choice, Quot.sound` |
| `Validator.S3.stateRel_with_memory` | `propext, Quot.sound` |
| `Validator.S3.lexer_compiles_with` | `propext, Classical.choice, Quot.sound` |
| `Validator.S3.lexer_compatible` | `propext, Classical.choice, Quot.sound` |
| `Validator.S3.lexer_coverage` | `propext, Classical.choice, Quot.sound` |
| `Validator.S3.run_initialized` | `propext, Quot.sound` |
| `Validator.S3.raw_data_safe` | `propext, Quot.sound` |
| `Validator.S3.lexer_completion` | `propext, Classical.choice, Quot.sound` |
| `Validator.S3.lexer_encoded_refines` | `propext, Classical.choice, Quot.sound` |
| `Validator.S3.lexer_encoded_refines_at` | `propext, Classical.choice, Quot.sound` |
| `Validator.S3.lexer_arm64_run` | `propext, Classical.choice, Quot.sound` |
| `Validator.S3.lexer_abi` | `propext, Classical.choice, Quot.sound` |
| `Validator.Lower.FragmentV1.Simulation.entry_stateRel` | `propext, Classical.choice, Quot.sound` |
| `Validator.Lower.FragmentV1.Simulation.statement_steps` | `propext, Classical.choice, Quot.sound` |
| `Validator.Lower.FragmentV1.Simulation.frame_steps` | `propext, Classical.choice, Quot.sound` |
| `Validator.Lower.FragmentV1.Simulation.terminal_completion` | `propext, Classical.choice, Quot.sound` |
| `Validator.Showcase.FragmentV1.Lexer.RootSplit.snapshot_step` | `propext, Classical.choice, Quot.sound` |
| `Validator.Showcase.FragmentV1.Lexer.RootSplit.indentation_scan_step` | `propext,
 Classical.choice,
 Quot.sound` |
| `Validator.Showcase.FragmentV1.Lexer.RootSplit.refusal_recovery_step` | `propext,
 Classical.choice,
 Quot.sound` |
| `Validator.Showcase.FragmentV1.Lexer.RootSplit.structural_success_step` | `propext,
 Classical.choice,
 Quot.sound` |
| `Validator.Showcase.FragmentV1.Lexer.RootSplit.eof_step` | `propext, Classical.choice, Quot.sound` |
| `Validator.Showcase.FragmentV1.Lexer.RootSplit.checked_observation_step` | `propext,
 Classical.choice,
 Quot.sound` |
| `S4Shape.V2.RootJoint.scan_return_post` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.direct_scan_calls` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.RootJoint.direct_rows` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.ScanJoint.Sites.scan_refines` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.ScanJoint.Sites.scan_progress` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.ScanJoint.Sites.scan_values` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.ScanJoint.Sites.scan_memory` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.ScanJoint.Sites.scan_stores` | `propext, Classical.choice, Quot.sound` |
| `S4Shape.V2.ScanJoint.Sites.canonical_refines_of_root_rows` | `propext, Classical.choice, Quot.sound` |

## Decisions beyond the brief

[inferred] Implementation choices, all within the requested assembly repair:

1. Share the direct propositions at the existing generic consumer boundary,
   and make `CallsDirect` aliases, so the producers and stage consumers use
   exactly one contract definition without a circular import.
2. Split the existing path module into a low `VariantPathContract` and the
   previous syntax import boundary, rather than moving indentation syntax
   down into declaration emission.
3. Keep the complete refuted bundle under `RootJoint.Legacy`, move both
   refutations into that namespace, and leave no compatibility alias under
   the former live `Subrows` name.
4. Close the common semantic bundle in the base package and reuse it for
   both compiler headlines. Extend the existing base audit to include the
   new closed results. No new permanent audit script or gate was added.
5. Perform both the requested source grep and an additional temporary kernel
   declaration-cone traversal, because imported modules can contain unused
   legacy-looking definitions.

## Files

[observed] Created:

- `validator-s4shape/S4Shape/V2/Headline.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/DirectContract.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/Legacy.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/VariantPathContract.lean`
- `validator-s4v2r/S4V2R/V2/Headline.lean`
- `validator-s4v2r/V2FIN-NOTES.md`

[observed] Changed:

- `validator-s4shape/S4Shape/V2/Axioms.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/CallsCounterexample.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/CallsDirect.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/CallsEmitFamilies.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/CallsInput.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/CallsObstruction.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/Canonical.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/DeclarationCalls.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/DeclarationEmission.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/DedentBody.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/DedentCalls.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/FallbackPair.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/PhysicalStages.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/PushEmit.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/PushStage.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/ScanCalls.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/Trim.lean`
- `validator-s4shape/S4Shape/V2/RootJoint/VariantPath.lean`
- `validator-s4v2r/S4V2R/Axioms.lean`
- `validator-s4v2r/S4V2R/StatementPins.lean`

## Completion and UTC milestones

[observed] Targets 1–4 are complete. No proof obligation or interface request
remains in this lane. Receipt regeneration belongs to `sc-s4lgate`; this lane
has not run a receipt writer. The orchestrator must add the new files and rerun
`npm run check`, because the repository gate examines tracked files and this
lane is explicitly forbidden to stage or commit.

| UTC (`date -u`) | Milestone observed |
| --- | --- |
| 2026-10-26 17:38:13 | Start; clean `sc-s4v2fin` worktree |
| 2026-10-26 17:48:03 | Root direct assembly builds; both root field axiom reports checked |
| 2026-10-26 17:48:24 | Base headline builds |
| 2026-10-26 17:49:04 | Recipe headline builds |
| 2026-10-26 17:49:59 | Both full declaration-cone audits pass; headline axiom reports checked |
| 2026-10-26 17:50:53 | Legacy counterexample builds |
| 2026-10-26 17:52:55 | Default recipe build passes; exact admission audit 0 |
| 2026-10-26 17:53:31 | Default base-shape build passes |
| 2026-10-26 17:57:15 | Fresh S3 default audit and repository checks pass |
| 2026-10-26 17:58:32 | Final verification and handoff |

[observed] Completion precedes the one-hour checkpoint and the 2h15m proof
cutoff; neither checkpoint required an open-goal fallback or revised estimate.

## Complete source-closure grep

[observed] Paths are relative to the repository root. The only Legacy hits
are the standard-library `Std.Legacy.Range` operations named in the source.

```text
validator/Validator/Lower/FragmentV1/RecipeSyntax.lean:43:    StateT.pure, StateT.modifyGet, Std.Legacy.Range.forIn_eq_forIn_range',
validator/Validator/Lower/FragmentV1/RecipeSyntax.lean:44:    Std.Legacy.Range.size, List.range']
validator/Validator/Lower/FragmentV1/Simulation/Boundary/Builder.lean:102:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Boundary/EgressSyntax.lean:33:    Std.Legacy.Range.forIn_eq_forIn_range',Std.Legacy.Range.size,List.range',List.forIn_cons,
validator/Validator/Lower/FragmentV1/Simulation/Boundary/Modular.lean:77:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Boundary/NodeFree.lean:76:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Boundary/Prologue.lean:111:    Std.Legacy.Range.forIn_eq_forIn_range', Std.Legacy.Range.size, List.range',
validator/Validator/Lower/FragmentV1/Simulation/Boundary/FunctionSyntax.lean:78:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Boundary/ReturnProgram.lean:17:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Boundary/ReturnProgram.lean:32:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Boundary/ReturnProgram.lean:63:    simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Boundary/ExpressionScope.lean:121:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Frames/CallEntry/FunctionOrigin.lean:27:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Frames/CallEntry/FunctionOrigin.lean:97:      | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator/Validator/Lower/FragmentV1/Simulation/Frames/CallEntry/Nodes.lean:67:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Frames/ExplicitReturn/Trace.lean:111:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Frames/ReturnResume/ControlGhost.lean:38:            | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply tail_forIn; intro _ _)
validator/Validator/Lower/FragmentV1/Simulation/Frames/ReturnResume/ControlGhost.lean:55:            | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply tail_forIn; intro _ _)
validator/Validator/Lower/FragmentV1/Simulation/Frames/ReturnResume/CallExtraction.lean:205:            | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply tail_forIn; intro _ _)
validator/Validator/Lower/FragmentV1/Simulation/Frames/ImplicitReturn/NodeLabels.lean:89:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Frames/ImplicitReturn/NodeLabels.lean:390:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Frames/ImplicitReturn/NodeLabels.lean:404:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Frames/ReturnResume/FunctionKeys.lean:25:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply calls_forIn; intro _ _)
validator/Validator/Lower/FragmentV1/Simulation/Frames/ReturnResume/FunctionKeys.lean:85:          | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply calls_forIn; intro _ _)
validator/Validator/Lower/FragmentV1/Simulation/Frames/ExplicitReturn/TraceFunctions.lean:32:    | rw [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Frames/ExplicitReturn/TraceFunctions.lean:71:      | rw [Std.Legacy.Range.forIn_eq_forIn_range'])
validator/Validator/Lower/FragmentV1/Simulation/Frames/ReturnResume/FlowFunction.lean:25:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply tail_forIn; intro _ _)
validator/Validator/Lower/FragmentV1/Simulation/Frames/ReturnResume/Metadata.lean:76:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Statements/Data/FunctionContinuation.lean:81:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator/Validator/Lower/FragmentV1/Simulation/Frames/Build.lean:75:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Statements/ExpressionTrace.lean:22:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Statements/Extraction.lean:51:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator/Validator/Lower/FragmentV1/Simulation/Statements/Fallthrough/Function.lean:71:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']))
validator/Validator/Lower/FragmentV1/Simulation/Statements/LoopExit/Function.lean:73:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator/Validator/Lower/FragmentV1/Simulation/Statements/Metadata.lean:63:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Statements/Build.lean:73:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator/Validator/Lower/FragmentV1/Simulation/Statements/FunctionNodes.lean:26:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']))
validator/Validator/Lower/FragmentV1/Simulation/Statements/FunctionNodes.lean:108:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator/Validator/Lower/FragmentV1/Simulation/Statements/FunctionBuild.lean:26:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']))
validator/Validator/Lower/FragmentV1/Simulation/Statements/FunctionBuild.lean:62:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/R3/CallEntry/ExpressionScope.lean:129:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/CallEntry/Nodes.lean:69:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/Control/Metadata.lean:64:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/CallEntry/Tail.lean:71:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/Control/FunctionBody.lean:50:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/R3/Data/FunctionContinuation.lean:83:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/R3/Data/Metadata.lean:64:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/EndLabels.lean:89:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/EndLabels.lean:396:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/EndLabels.lean:410:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/Data/FunctionExtraction.lean:48:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/R3/LoopFunction.lean:75:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/R3/Data/ExpressionTrace.lean:22:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/RowTail.lean:72:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/ReturnTraceFunctions.lean:34:    | rw [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/ReturnTraceFunctions.lean:73:      | rw [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/R3/Control/Tail.lean:74:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/ReturnTrace.lean:110:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/Control/FunctionNodes.lean:27:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']))
validator-s4homes/S4Homes/R3/Control/FunctionNodes.lean:109:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/R3/TestSupport/Extraction.lean:51:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/R3/LoopNodes.lean:29:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']))
validator-s4homes/S4Homes/R3/LoopNodes.lean:112:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/R3/TestSupport/ExpressionTrace.lean:25:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/TestSupport/FunctionBuild.lean:26:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']))
validator-s4homes/S4Homes/R3/ReturnResume/FlowFunction.lean:24:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply tail_forIn; intro _ _)
validator-s4homes/S4Homes/R4/SyntaxFunction.lean:75:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/RowExtraction.lean:83:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/R3/Data/FunctionNodes.lean:26:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']))
validator-s4homes/S4Homes/R3/Data/FunctionNodes.lean:109:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/R3/ReturnResume/ImageKeys.lean:28:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply calls_forIn; intro _ _)
validator-s4homes/S4Homes/R3/ReturnResume/ImageKeys.lean:78:          | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply calls_forIn; intro _ _)
validator-s4homes/S4Homes/R3/Data/Build.lean:73:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/RecipeSyntax.lean:41:    StateT.pure, StateT.modifyGet, Std.Legacy.Range.forIn_eq_forIn_range',
validator-s4homes/S4Homes/R3/RecipeSyntax.lean:42:    Std.Legacy.Range.size, List.range']
validator-s4homes/S4Homes/Recipe/CallRows/CallEntry/Nodes.lean:72:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R4/SyntaxExpressionScope.lean:123:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/Recipe/CallRows/CallEntry/FunctionOrigin.lean:31:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/Recipe/CallRows/CallEntry/FunctionOrigin.lean:103:      | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/Recipe/CallRows/CallEntry/Tail.lean:74:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/ReturnResume/Build.lean:71:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R4/SyntaxEgress.lean:30:    Std.Legacy.Range.forIn_eq_forIn_range',Std.Legacy.Range.size,List.range',List.forIn_cons,
validator-s4homes/S4Homes/R3/TestSupport/FunctionNodes.lean:26:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']))
validator-s4homes/S4Homes/R3/TestSupport/FunctionNodes.lean:109:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/R3/CallEntry/FunctionOrigin.lean:29:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/CallEntry/FunctionOrigin.lean:101:      | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/R3/TestSupport/Metadata.lean:65:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R4/SyntaxModular.lean:80:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/Recipe/CallRows/ReturnResume/Metadata.lean:76:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/Control/FunctionTraversal.lean:70:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']))
validator-s4homes/S4Homes/Recipe/CallRows/ReturnResume/ImageKeys.lean:30:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply calls_forIn; intro _ _)
validator-s4homes/S4Homes/Recipe/CallRows/ReturnResume/ImageKeys.lean:80:          | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply calls_forIn; intro _ _)
validator-s4homes/S4Homes/R3/ReturnResume/Metadata.lean:73:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R4/SyntaxReturnProgram.lean:20:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R4/SyntaxReturnProgram.lean:35:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R4/SyntaxReturnProgram.lean:67:    simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/RowNodes.lean:73:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/TestSupport/Build.lean:75:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/Recipe/CallRows/CallEntry/ExpressionScope.lean:132:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/Recipe/Control/FunctionBody.lean:58:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/R4/SyntaxBuilder.lean:104:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R4/SyntaxNodeFree.lean:78:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/Recipe/QRet/RowExtraction.lean:84:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/Recipe/QRet/EndLabels.lean:90:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/Recipe/QRet/EndLabels.lean:430:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/Recipe/QRet/EndLabels.lean:444:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R3/ReturnResume/Nodes.lean:356:            | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply tail_forIn; intro _ _)
validator-s4homes/S4Homes/R3/ReturnResume/Nodes.lean:373:            | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply tail_forIn; intro _ _)
validator-s4homes/S4Homes/Recipe/Data/FunctionExtraction.lean:53:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/R3/RowReferences.lean:170:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/Recipe/QRet/LoopNodes.lean:30:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']))
validator-s4homes/S4Homes/Recipe/QRet/LoopNodes.lean:113:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/Recipe/CallRows/ReturnResume/Nodes.lean:358:            | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply tail_forIn; intro _ _)
validator-s4homes/S4Homes/Recipe/CallRows/ReturnResume/Nodes.lean:375:            | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply tail_forIn; intro _ _)
validator-s4homes/S4Homes/Recipe/QRet/ReturnTrace.lean:111:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/Recipe/CallRows/ReturnResume/FlowFunction.lean:26:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']; apply tail_forIn; intro _ _)
validator-s4homes/S4Homes/Recipe/Control/FunctionNodes.lean:60:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/Recipe/R4/ReturnProgram.lean:39:    simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/R4/SyntaxAction.lean:42:    StateT.pure, StateT.modifyGet, Std.Legacy.Range.forIn_eq_forIn_range',
validator-s4homes/S4Homes/R4/SyntaxAction.lean:43:    Std.Legacy.Range.size, List.range']
validator-s4homes/S4Homes/R4/SyntaxPrologue.lean:95:    Std.Legacy.Range.forIn_eq_forIn_range', Std.Legacy.Range.size, List.range',
validator-s4homes/S4Homes/Recipe/TestSupport/Extraction.lean:60:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/Recipe/QRet/ReturnTraceFunctions.lean:35:    | rw [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/Recipe/QRet/ReturnTraceFunctions.lean:74:      | rw [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/Recipe/QRet/LoopFunction.lean:76:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4shape/S4Shape/V2/EntryShape.lean:22:  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
validator-s4shape/S4Shape/V2/EntryShape.lean:26:  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
validator-s4shape/S4Shape/V2/EntryShape.lean:30:  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
validator-s4shape/S4Shape/V2/EntryShape.lean:36:  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
validator-s4homes/S4Homes/Recipe/Data/FunctionContinuation.lean:88:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/Recipe/QRet/RowReferences.lean:171:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/Recipe/Data/FunctionNodes.lean:31:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']))
validator-s4homes/S4Homes/Recipe/Data/FunctionNodes.lean:114:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4homes/S4Homes/Recipe/TestSupport/FunctionNodes.lean:61:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
validator-s4shape/S4Shape/EmitCode.lean:78:  simp only [Rewrite.compact, Std.Legacy.Range.forIn_eq_forIn_range',
validator-s4shape/S4Shape/EmitCode.lean:94:  simp only [Rewrite.compact, Std.Legacy.Range.forIn_eq_forIn_range',
validator-s4shape/S4Shape/EmitCode.lean:113:  simp only [Rewrite.compact, Std.Legacy.Range.forIn_eq_forIn_range',
validator-s4shape/S4Shape/Callee/LiteProgram.lean:19:  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
validator-s4homes/S4Homes/Recipe/Control/FunctionTraversal.lean:77:    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']))
validator-s4homes/S4Homes/Recipe/QRet/RowNodes.lean:74:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4homes/S4Homes/Recipe/QRet/RowTail.lean:73:  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
validator-s4shape/S4Shape/V2/Root/ProgressFrame.lean:16:  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
validator-s4shape/S4Shape/V2/RootMemory/Entry.lean:73:  simp only [Rewrite.compact, Std.Legacy.Range.forIn_eq_forIn_range', List.forIn_pure_yield_eq_foldl]
validator-s4shape/S4Shape/V2/ScanJoint/ColorClosed.lean:79:def Remaining.subrows (rows : Remaining) : Subrows :=
validator-s4shape/S4Shape/V2/ScanValueHelpers.lean:13:  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
validator-s4shape/S4Shape/V2/ScanJoint/ColorJoin.lean:60:structure Subrows : Prop where
validator-s4shape/S4Shape/V2/ScanJoint/ColorJoin.lean:65:def Subrows.rows (subrows : Subrows) (emits : EmitCalls) (emit : S4Shape.V2.EmitRefines) : Rows where
```
