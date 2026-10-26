import S4Shape.V2.Root.ProgressLocal
import S4Shape.V2.Root.ProgressAudit
import Lean

/-!
[observed] Round-two audit includes every replay layer and checks the exact
SemanticRows.rootProgress function type. The concrete LocalRows witness remains
an explicit hypothesis; this is not an unconditional root-completion theorem.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the new finite-path assembly without adding trusted assumptions.
-/
namespace S4Shape.V2.RootProgress
open Validator Showcase.FragmentV1

example (related : EntryInput → EntryInput → Config → Config → Prop)
    (rows : LocalRows related) : EmitRefines → ScanRefines → RootCompletes :=
  root_progress_of_local_rows related rows

example (related : EntryInput → EntryInput → Config → Config → Prop)
    (rows : LocalRows related) : Rows := replay_rows_of_local_rows related rows

open Lean Elab Command in
run_cmd do
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let checked := #[``root_completes_eq_started,``frozen_completion,
    ``output_ready_of_observed,``public_token_byte,``public_refusal_byte,
    ``initialized_output_eq,``output_ready_of_replay,
    ``ReplayPrefix.refl,``ReplayPrefix.trans,``ReplayPrefix.single,
    ``ReplayResult.prepend,``replay_returned,``replay_return_step,
    ``completed_results_eq,``access_safe_mono,``access_safe_completed_add,``access_safe_of_completed,
    ``segment_prefix,``returning_prefix,``call_segment_prefix,
    ``variant_root_callers_empty,``ready_read_is_formal,``initial_subst_reads,``initial_root_constants,
    ``PureReplay.subst_eval,``PureReplay.subst_evalList,``PureReplay.subst_evalBool,
    ``PureReplay.eval_congr_reads,``PureReplay.evalList_congr_reads,
    ``PureReplay.env_valid_invalidate,``PureReplay.env_valid_assign,
    ``PureReplay.subst_reads_of_env_valid,``PureReplay.forward_assign_env_valid,
    ``substituted_guard_prefix,``substituted_fact_prefix,``substituted_invariant_prefix,
    ``substituted_assign_prefix,``substituted_branch_prefix,
    ``certified_replay_of_step_rows,``replay_result_eq,``replay_protection,``replay_output,
    ``replay_rows_of_certified,``replay_rows_of_step_rows,``root_progress_of_certified_replay,
    ``root_progress_of_step_rows,``exhausted_of_steps,``steps_shorter_than_completion,
    ``replay_returned_chunks,``chunk_rows_of_step_rows,``certified_replay_of_chunk_rows,
    ``replay_rows_of_chunk_rows,``root_progress_of_chunk_rows,``return_replay_of_alignment,
    ``chunk_rows_of_local_rows,``replay_rows_of_local_rows,``root_progress_of_local_rows]
  for name in checked do
    let axioms ← collectAxioms name
    unless axioms.all standard.contains do
      throwError "{name}: unexpected axioms {axioms.toList}"
  logInfo m!"Root progress round 2: {checked.size} checked cones; zero admissions; LocalRows remains explicit (relation, initial, internal, helper, return alignment)."

#print axioms replay_rows_of_local_rows
#print axioms root_progress_of_local_rows
end S4Shape.V2.RootProgress
