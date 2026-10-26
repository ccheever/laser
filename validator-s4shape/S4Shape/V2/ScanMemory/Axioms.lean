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

run_cmd do
  let standard := #[``propext, ``Classical.choice, ``Quot.sound]
  let closed := #[``replay_agrees_at, ``traces_agree, ``Trace.logged,
    ``Trace.within_of_log, ``Trace.byteEffect, ``Trace.initialized_mono,
    ``step_trace, ``steps_trace, ``segment_trace, ``segment_nextCell,
    ``scan_writes_eq, ``frozen_run, ``FrozenRun.trace,
    ``scan_locals_surface, ``frozen_surface, ``scan_surface,
    ``paired_traces, ``paired_basic_effects, ``assemble, ``S4Shape.V2.scan_memory]
  for name in closed do
    let axioms ← collectAxioms name
    unless axioms.all standard.contains do
      throwError "{name}: nonstandard axioms/admissions {axioms.toList}"
  logInfo m!"scan_memory: {closed.size} checked proof cones; zero admissions; three explicit residual subrows."

#print axioms S4Shape.V2.scan_memory
#print axioms S4Shape.V2.ScanMemory.frozen_run
#print axioms S4Shape.V2.ScanMemory.scan_surface
#print axioms S4Shape.V2.ScanMemory.paired_basic_effects
end S4Shape.V2.ScanMemory.Audit
