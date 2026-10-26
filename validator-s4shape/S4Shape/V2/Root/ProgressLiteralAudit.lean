import S4Shape.V2.Root.ProgressLiteralBody
import S4Shape.V2.Root.ProgressReplayAudit
import Lean

/-!
[observed] Audit the literal replay cones, including the exact original row
interface. BodyRows remains an explicit hypothesis; no unconditional root
progress or full semantic package is asserted.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — inspect every new replay layer for admissions.
-/
namespace S4Shape.V2.RootProgress
open Validator Showcase.FragmentV1

example (rows : Literal.BodyRows) : EmitRefines → ScanRefines → RootCompletes :=
  Literal.root_progress_of_body rows

example (rows : Literal.BodyRows) : Rows := Literal.replay_rows_of_body rows

open Lean Elab Command in
run_cmd do
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let checked := #[``Lockstep.scalar_return,
    ``Literal.root_shape,``Literal.after_stores_shape,``Literal.outer_shape,
    ``Literal.prep_shape,``Literal.condition_shape,``Literal.after_snapshot_shape,
    ``Literal.return_setup_shape,``Literal.return_exec,``Literal.return_replay,
    ``Literal.replay_context_of_entry,``Literal.sequence_prefix,``Literal.scalar_prefix,``Literal.scalar_exec,
    ``Literal.scalar_parts,``Literal.initial_lengths,``Literal.initial_scalars,
    ``Literal.literal_level_lookup,``Literal.literal_level_lengths,``Literal.literal_stores_exec,
    ``Literal.literal_stores_prefix,``Literal.consumed_exec,``Literal.model_scratch,
    ``Literal.finish_initialization,``FrozenInit.model_bytes,``FrozenInit.stores_path_model,
    ``FrozenInit.initialized_model,``FrozenInit.source_initialized,
    ``Literal.initialized_inputs,``Literal.initial_models_agree,``Literal.initial_stores_replay,
    ``Literal.return_pair_of_eof,``Literal.line_replayed,``Literal.outer_replayed,
    ``Literal.frozen_remainder,``Literal.certified_replay_of_regions,``Literal.replay_rows_of_regions,
    ``Literal.root_progress_of_regions,``Literal.eof_shape,``Literal.frozen_eof_suppressed_exec,
    ``Literal.literal_eof_suppressed_prefix,``Literal.eof_suppressed,``Literal.eof_replay_of_enabled,
    ``Literal.annotation_invariants,``Literal.annotation_rank,``Literal.annotation_rank_checks,
    ``Literal.header_checks,``Literal.header_test,``Literal.header_rank_checks,
    ``Literal.header_rank_value,``Literal.literal_header_admission,``Literal.pair_after_header,
    ``Literal.physical_replay_of_front,``Literal.region_rows_of_body,
    ``Literal.certified_replay_of_body,``Literal.replay_rows_of_body,``Literal.root_progress_of_body]
  for name in checked do
    let axioms ← collectAxioms name
    unless axioms.all standard.contains do
      throwError "{name}: unexpected axioms {axioms.toList}"
  logInfo m!"Root progress literal round: {checked.size} checked cones; zero admissions; six BodyRows remain explicit."

#print axioms Literal.initial_stores_replay
#print axioms Literal.eof_suppressed
#print axioms Literal.literal_header_admission
#print axioms Literal.root_progress_of_body
end S4Shape.V2.RootProgress
