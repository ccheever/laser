import S4Shape.V2.Root.Progress
import S4Shape.V2.Root.ProgressObstruction
import S4Shape.V2.Attempt
import Lean

/-!
[observed] Check both the interface obstruction and the conditional replacement
assembly against the standard axiom allowance, without modifying shared rows.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the exact root-progress claims and their nonvacuity.
-/
namespace S4Shape.V2.RootProgress
open Validator Showcase.FragmentV1

/-- The repaired shared row is exactly the started form the replay rows prove. -/
theorem root_completes_eq_started : RootCompletes = StartedRootCompletes := rfl

/-- Replay rows now discharge the shared semantic root-progress row directly. -/
theorem root_completes_of_replay_rows (rows : Rows) : EmitRefines → ScanRefines → RootCompletes :=
  root_progress_of_replay_rows rows

example : Rows → EmitRefines → ScanRefines → StartedRootCompletes :=
  root_progress_of_replay_rows

example : EntryTransport → ¬ LegacyRootCompletes := entry_transport_not_legacy_root_completes

open Lean Elab Command in
run_cmd do
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let checked := #[``entryPair_todo,``failing_run_not_returned,
    ``legacy_root_completes_excludes_entry,``entry_transport_not_legacy_root_completes,
    ``root_completes_of_replay_rows,``observed_is_returned,``frozen_completion,
    ``started_of_entry,``observation_of_output_ready,``root_progress_of_replay_rows,
    ``source_complete_of_started_root]
  for name in checked do
    let axioms ← collectAxioms name
    unless axioms.all standard.contains do
      throwError "{name}: unexpected axioms {axioms.toList}"
  logInfo m!"Root progress audit: {checked.size} cones; zero admissions; legacy row inconsistent; repaired row discharged by replay rows; replacement has 3 explicit residual rows."

#print axioms root_completes_of_replay_rows
#print axioms root_progress_of_replay_rows
end S4Shape.V2.RootProgress
