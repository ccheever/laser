import S4Shape.V2.Scan.Progress
import S4Shape.V2.Scan.FrozenRoutes
import S4Shape.V2.Scan.Resources
import Lean

/-!
[observed] Scan-progress audit, included by the package default audit. The
literal syntax certificates are closed; body transports remain explicit.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — inspect the actual dependency cones and canonical row type.
-/
namespace S4Shape.V2.ScanProgress.Audit
open Lean Elab Command
set_option maxRecDepth 32768
set_option maxHeartbeats 0
set_option Elab.async false

example : BodyRows → EmitRefines → IdentRefines →
    Completes LaserFragment.fn_934 shapeScan S4Shape.ScanPre := scan_progress_of_rows

run_cmd do
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let closed := #[``code_rows,``params_eq,``name_eq,``scan_spine,``body_shape,``outer_shape,``annotation_eq,``cursor_decl,
    ``Path.refl,``Path.trans,``Path.todoStep,``Path.of_checked,``paired_runs_of_paths,
    ``origin_of_entries,``Sync.with_todo,``Sync.variant_source,``Sync.header_inputs,
    ``target_checks,``target_rank_checks,``target_rank,``target_condition,``target_prep,
    ``target_admission,``target_entry_inputs,``target_initialization,``initialization_pair,
    ``admission_pair,``body_progress,``header_progress,``loop_pair,
    ``S4Shape.V2.scan_progress_of_rows,``frozen_scan_complete,``frozen_whitespace,
    ``frozen_comment,``frozen_routing,``frozen_body_progress,
    ``Sync.source_bytes,``Sync.source_initialized,``Sync.byte_eq,``Sync.caller_cells,
    ``Sync.variant_tokens,``Sync.source_fetch,``Sync.source_lengths]
  for name in closed do
    let axioms ← collectAxioms name
    unless axioms.all standard.contains do
      throwError "{name}: nonstandard axioms/admissions {axioms.toList}"
  logInfo m!"V2 scan_progress: {closed.size} checked result cones; zero admissions. Literal syntax is closed; five body transports remain explicit parameters."

#print axioms S4Shape.V2.scan_progress_of_rows
#print axioms frozen_scan_complete
#print axioms frozen_body_progress
#print axioms scan_spine
end S4Shape.V2.ScanProgress.Audit
