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

/-- This identifies a defect in the current proposed row conjunction, not in
the frozen specification, canonical Refines, or the proved S3 theorem. -/
theorem current_rows_inconsistent (static : StaticRows) : ¬ SemanticRows := by
  intro semantic
  exact entry_transport_not_root_completes static.entry
    (semantic.rootProgress emit_refines (scan_refines_of_rows semantic))

example : Rows → EmitRefines → ScanRefines → StartedRootCompletes :=
  root_progress_of_replay_rows

example : EntryTransport → ¬ RootCompletes := entry_transport_not_root_completes

open Lean Elab Command in
run_cmd do
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let checked := #[``entryPair_todo,``failing_run_not_returned,
    ``root_completes_excludes_entry,``entry_transport_not_root_completes,
    ``current_rows_inconsistent,``observed_is_returned,``frozen_completion,
    ``started_of_entry,``observation_of_output_ready,``root_progress_of_replay_rows,
    ``source_complete_of_started_root]
  for name in checked do
    let axioms ← collectAxioms name
    unless axioms.all standard.contains do
      throwError "{name}: unexpected axioms {axioms.toList}"
  logInfo m!"Root progress audit: {checked.size} cones; zero admissions; original rows inconsistent; replacement has 3 explicit residual rows."

#print axioms current_rows_inconsistent
#print axioms root_progress_of_replay_rows
end S4Shape.V2.RootProgress
