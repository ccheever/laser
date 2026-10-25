# Frame-transfer parallel proof split

[inferred] Session-2 handoff, following the orchestrator's split brief. Each row
owns one directory below `Frames/`; implementations must not import another
row's `Step.lean`. Freeze [Split.lean](Split.lean),
[SplitAssembly.lean](SplitAssembly.lean), and the existing shared simulation
contracts during the parallel pass. Helpers already present in this directory
are proved ingredients, not callbacks to unfinished simulations.

[observed] The unchanged public theorem is
`Validator.Lower.FragmentV1.Simulation.frame_steps` in
[Frames.lean](../Frames.lean#L32). Its body applies
`Frames.frame_steps_of_cases` from [SplitAssembly.lean](SplitAssembly.lean#L13).
That assembly inverts the actual source step with `sourceTransfer`, handles
calls directly, and composes preparation with resumption for both return forms.
It assumes no statement theorem or callee summary.

## Frozen contracts and ownership

[observed] All names below are in
`Validator.Lower.FragmentV1.Simulation.Frames`. Exact quantified statements
are the linked predicates in `Split.lean`; the linked `Step.lean` declarations
instantiate them from `Static` and, only where needed, `ExpressionCorrect`.

| Exclusive directory | Named sub-lemma / exact statement | Remaining agent-minutes |
| --- | --- | ---: |
| `CallEntry/` | [`call_entry`](CallEntry/Step.lean#L15): [`CallEntryCorrect`](Split.lean#L37) | 100–140 |
| `ExplicitReturn/` | [`explicit_return`](ExplicitReturn/Step.lean#L13): [`ExplicitReturnCorrect`](Split.lean#L47) | 50–80 |
| `ImplicitReturn/` | [`implicit_return`](ImplicitReturn/Step.lean#L12): [`ImplicitReturnCorrect`](Split.lean#L58) | 25–45 |
| `ReturnResume/` | [`return_resume`](ReturnResume/Step.lean#L12): [`ReturnResumeCorrect`](Split.lean#L66) | 90–130 |

[inferred] Estimates are planning judgments, not measured proof durations:
265–395 agent-minutes total; 100–140 minutes on the longest independent row.
These are four proofs, with one admission per named theorem. No definition,
contract, assembly, or old helper is admitted.

[observed] Calls go from caller `StateRel` through spills, arguments, BL and
the callee prologue to full callee `StateRel`. Both return preparations go
from callee `StateRel` to [ReturnReady](Split.lean#L25). Resumption goes from
`ReturnReady` through saved-link egress, caller reload and result copies to
full caller `StateRel`. Resumption takes no `ExpressionCorrect` hypothesis;
the implicit case needs neither expressions nor resumption's implementation.

[observed] `ReturnReady` supplies only the callee `DataRel`, an actual
successful `returnValues ir values`, the callee layout and function identity,
canonical initialized eight-byte [ResultSlots](Split.lean#L14) with explicit
arity, the actual `nestedReturn` instruction slice, and PC at that slice.
It supplies no execution oracle, caller reactivation, or post-return relation.
The original source configuration remains the callee until resumption; the
actual PC may differ from its ghost PC in `DataRel`.

## Work-unit obligations

### `call_entry`

[observed] Available helpers: `source_call_preserved`, `prepareCall_effect`,
`prepareCall_aliases`, `prepareCall_frameShape`, `call_frame_separate`,
`encoded_spill`, `spilled_register_values`, `deactivate_current`,
`pushed_callers`, `encoded_value_argument`, `encoded_inout_argument`,
`encoded_descriptor_argument`, `encoded_bl_data`, `dataRel_memoryFrame`,
`static_resolution`, `related_context`, `isolate` / `tail_call`, and
`resolved_instruction_slice`. Their modules are imported by this row or
available under `Frames/`; `CallGraph`, `Fresh`, `Owners`, `Roots`, `Buffers`,
`Storage` and `MetadataMemory` provide the supporting source/storage facts.

[inferred] Remaining local premises:

1. From `completeControl`, the syntactic certificate, and the successful
   `prepareCall`, locate the actual spill and argument substreams, every
   expression slice, the linked branch, its return site and the callee prologue.
2. Match formal names to checked homes/descriptors; discharge slot membership,
   bounds, source initialization, fresh-frame separation, argument arity and
   left-to-right preparation. Preserve earlier slots across later evaluations.
3. Prove saved LR, zeroed nonparameter homes, parameter registers and canonical
   memory agree with the newly prepared source cells. Establish the complete
   callee `current` relation, `HomeStorage`, descriptors and constants.
4. Preserve old caller bindings after spilling, ancestor identities and frame
   freshness; construct `SavedLinkRel`, `Suspended`, and the callee's complete
   structural control. Assemble every remaining `StateRel` field and segment.

### `explicit_return`

[observed] Available helpers: `returnValues_next`, `returnValues_preserves`,
`source_frame_preserved`, `related_context`, `static_resolution`,
`isolate` / `tail_statement`, `evaluation_preserves_result`,
`evaluation_preserves_slot`, `result_temporary_separate`,
`result_is_slot`, `dataRel_memoryFrame`, `compactStore_outside`,
`store_slotSame`, `placed_of_public_agreement`, `static_egress_slice`, and
the safe/located linear-code composition rules.

[inferred] Remaining local premises:

1. Extract each expression/store slice in the exact certified `.ret` node and
   the final branch to the function return label. Match source values and the
   allocated result list; do not rely only on a truncated zip.
2. Induct through evaluation and full eight-byte stores, maintaining the callee
   `DataRel`, each initialized result and all earlier stored values. The
   existing argument-store helper requires a different static frame, so own
   result stores need a local specialization using `dataRel_memoryFrame` and
   checked result/live-slot separation.
3. Locate/execute the branch and relate its target to the actual egress slice.
   Remove the irrelevant `todo` update in the source `returnValues` premise,
   then construct `ReturnReady`. Handle empty explicit returns as well.

### `implicit_return`

[observed] Available helpers: `returnValues_void`, `returnValues_next`,
`nested_not_entry`, `static_egress_slice`, `lowerFunction_egress`,
`related_context`, `static_resolution`, `lowerProgram_member`,
`resolved_instruction_slice`, `gatherLabels_mark`, `dataRel_of_stateRel`,
and the empty `Word.Segment`.

[inferred] Remaining local premises:

1. Use the successful nested source return to exclude the entry function.
2. Connect the current empty task list's exact end-function node and PC to the
   `nestedReturn` slice extracted from that function's lowering. Mere existence
   of an egress somewhere in the image does not discharge the PC premise.
3. Use `frameShape` and checked frame allocation to prove `layout.results = []`.
   Construct empty `ResultSlots`, retain `DataRel`, and use a zero-word segment.

[observed] Optional starter completed in
[ImplicitReturn/Ready.lean](ImplicitReturn/Ready.lean): `void_result_slots`
proves the arity/empty-slot obligation; `statement_node_not_end` and
`empty_current_end` identify the exact current end-node shape and root path;
`implicit_return_of_slice` proves readiness and the zero-word segment from a
located slice. `implicit_return` now uses these facts and proves that the
callee is not the entry function. Its single remaining admission extracts the
egress instruction slice **together with its PC**, using that specific end
node. The existence-only `static_egress_slice` cannot by itself identify the
runtime PC. The row's estimate remains conservative after this starter.

### `return_resume`

[observed] Available helpers: `nested_saved_link`, `encoded_nestedReturn`,
`encoded_reload`, `stateRel_pop_void`, `encoded_void_return`,
`returnValues_next`, `returnValues_void`, `binding_home_storage`,
`encoded_copyResult`, `copyResult_recipe`, `copyResult_safe`,
`binding_cell_address`, `cell_address_unique`, `cell_address_separate`,
`bindingRel_setCell`, `olderCallers_pop`, `bindingRel_reactivate`,
`scalar_store_read`, `copyResult_frame_canonical`, and
`copyResult_indirect_canonical`.

[inferred] Remaining local premises:

1. Recover the callee's saved link and specific suspended call from `DataRel`;
   unify its layout with `ReturnReady`'s layout by `layout_unique`. Instantiate
   the proved egress helper at a ghost PC if needed; its actual located slice
   and execution must start at the real egress PC.
2. From the certificate and `suspendedControl`, locate the caller's reload and
   each result-copy substream at the saved return byte. This row owns that
   metadata extraction, independent of call-entry's proof.
3. Reload caller registers before writing destinations. Induct through source
   `assignValues` and machine copies together, maintaining later result slots,
   canonical high bytes, initialization, descriptor/link/host/public storage,
   and every alias of a changed ancestor cell. Direct register destinations
   require the corresponding register update in addition to memory aliases.
4. Prove complete caller control after all copies, restore the older suspended
   chain and all `StateRel` fields. For zero results, reuse the proved void-pop
   path after discharging its actual reload-location/control premises.

## Decisions and interface requests

[inferred] Choices made here: four directories with one admission each; a common
boundary immediately before callee egress; result stores belong to preparation,
result copies belong to resumption; arity and initialization are explicit;
only call/explicit-return proofs assume expression correctness. The two return
preparations do not assume `return_resume`; only the proved assembly composes
their statements. No shared interface change is requested. No frozen IR guard
counterexample was found in this split pass.

## Milestones

[observed] One agent; agent-minutes charge elapsed wall time. UTC readings use
`date -u`; “by” records the first reading after a completed build.

| UTC on 2026-10-25 | Agent-minutes | Milestone |
| --- | ---: | --- |
| 16:07:43 | 0.00 | Start |
| by 16:10:54 | 3.18 | Split contracts and all four work units stated and built |
| by 16:11:19 | 3.60 | Parameterized assembly proved and built |
| 16:12:47 | 5.07 | SPLIT.md written |
| by 16:17:34 | 9.85 | Smallest work unit started; four helper facts proved and built |
| 16:19:40 | 11.95 | End; final builds, kernel audit and repository/ownership checks passed |

[observed] The assembled `frame_steps` builds and prints
`[propext, sorryAx, Classical.choice, Quot.sound]`; the parameterized
`frame_steps_of_cases` prints only `[propext, Quot.sound]`. Initial assembly
elaboration rejected a reserved identifier (`prefix`); renaming the local
witness to `front` resolved it.

## Verification receipt

[observed] Commands ran from `validator/` unless indicated. `LEAN_NUM_THREADS=1`
was used for the serial final scoped builds. All final results below pass:

| Command | Result |
| --- | --- |
| `lake build Validator.Lower.FragmentV1.Simulation.Frames.SplitAssembly` | 644 jobs; assembly axioms only `propext`, `Quot.sound` |
| `lake build Validator.Lower.FragmentV1.Simulation.Frames.ImplicitReturn.Ready` | 644 jobs; all four helper facts use only standard axioms |
| `lake build Validator.Lower.FragmentV1.Simulation.Frames.ImplicitReturn.Step` | 650 jobs; one authorized named admission |
| `lake build Validator.Lower.FragmentV1.Simulation.Frames` | 743 jobs; composed headline has no direct admission |
| `lake env lean -j1 -M38000 /private/tmp/sc-s3simf2-audit.lean` | 871 declarations, 158 definitions, 694 theorem bodies synchronously rechecked; exactly the four named direct admissions, no added axiom or admitted definition |
| `npm run check` (repository root) | 22/22 regression tests; issue format passed; 127 LLP docs, 1,736 references, zero errors/unchecked; 4.05 seconds |
| `git diff --check` (repository root) | Passed |
| Python ownership and line-cap assertions over `git ls-files --modified --others --exclude-standard` | Nine changed/new files, all within ownership; largest new Lean file 97 lines |
| Python local-link and LLP-target assertions | All SPLIT.md targets and all new LLP references resolve |

[observed] Initial attempts: the assembly build failed on `prefix` before the
rename; the starter helper build failed on membership-disjunction association
and another reserved identifier, then passed after local corrections. The
first temporary kernel audit returned exit zero but logged Lean internal name
normalization panics when re-adding private declarations. It was rejected as
verification evidence; a corrected audit with globally unique quoted names
passed without panics. `ps` was sandbox-denied. No large concrete evaluation or
full-tree rebuild was requested; the kernel recheck used one thread and a
38,000 MB Lean heap limit. Logs are `/private/tmp/sc-s3simf2-*.log`.

[observed] `Frames.lean` is the only modified tracked file. Eight new files
remain untracked under the lane's no-`git add` instruction; no commit or index
mutation was made. The repository gate checks tracked files, so the
orchestrator must repeat it after staging. Lean built the new sources directly,
and the ownership/line-cap assertions included them. Shared contracts, shared
assembly, interface, emitted words and frozen IR were not edited.
