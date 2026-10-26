import S4Shape.V2.ScanMemory
import Lean

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the row assembly and its actual dependency cones.
namespace S4Shape.V2.ScanMemory.Audit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Lean Elab Command
set_option maxRecDepth 32768
set_option maxHeartbeats 0
set_option Elab.async false

example : Rows → EmitRefines → IdentRefines →
    MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable := scan_memory

example : ReplayRows → EmitRefines → IdentRefines →
    MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable := scan_memory_of_replay
example : RouteReplay.LiteralRows → EmitRefines → IdentRefines →
    MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable := RouteReplay.memory_of_literal_routes
example : FrozenReturnMatches := frozen_return_matches

run_cmd do
  let standard := #[``propext, ``Classical.choice, ``Quot.sound]
  let closed := #[``replay_agrees_at, ``traces_agree, ``Trace.logged,
    ``Trace.within_of_log, ``Trace.byteEffect, ``Trace.initialized_mono,
    ``step_trace, ``steps_trace, ``segment_trace, ``segment_nextCell,
    ``scan_writes_eq, ``frozen_run, ``FrozenRun.trace,
    ``ControlOrder.step_decreases, ``ControlOrder.return_barrier,
    ``ControlOrder.returned_segment_unique, ``ControlOrder.returned_segment_values,
    ``ControlOrder.prefix_bound_of_return, ``frozen_return_matches,
    ``resume_aligned_of_return, ``call_cut_of_refines_to_return,
    ``token_trace, ``frozen_emit_trace, ``variant_emit_trace, ``emit_store_traces,
    ``step_silent_trace, ``call_trace, ``emit_call_traces,
    ``CallLockstep.traces, ``store_traces_of_call_alignment, ``rows_of_replay, ``scan_memory_of_replay,
    ``readonly_of_rows, ``RouteReplay.natural_finish, ``RouteReplay.finish_of_read_effects,
    ``RouteReplay.memory_of_routes, ``RouteReplay.progress_of_routes,
    ``RouteReplay.whitespace_of_target, ``RouteReplay.comment_of_target, ``RouteReplay.memory_of_literal_routes,
    ``segment_frame, ``variant_frame, ``prepareCall_cells, ``ordinary_cells,
    ``segment_cells, ``variant_cells, ``variant_cell_frame,
    ``scan_locals_surface, ``frozen_surface, ``scan_surface,
    ``paired_traces, ``paired_basic_effects, ``assemble, ``S4Shape.V2.scan_memory]
  for name in closed do
    let axioms ← collectAxioms name
    unless axioms.all standard.contains do
      throwError "{name}: nonstandard axioms/admissions {axioms.toList}"
  logInfo m!"scan_memory: {closed.size} checked proof cones; zero admissions; two explicit residual subrows; three smaller call-replay subrows."

#print axioms S4Shape.V2.scan_memory
#print axioms S4Shape.V2.ScanMemory.RouteReplay.memory_of_literal_routes
#print axioms S4Shape.V2.ScanMemory.scan_memory_of_replay
#print axioms S4Shape.V2.ScanMemory.frozen_return_matches
#print axioms S4Shape.V2.ScanMemory.emit_store_traces
#print axioms S4Shape.V2.ScanMemory.variant_cells
#print axioms S4Shape.V2.ScanMemory.frozen_run
#print axioms S4Shape.V2.ScanMemory.scan_surface
#print axioms S4Shape.V2.ScanMemory.paired_basic_effects
end S4Shape.V2.ScanMemory.Audit
