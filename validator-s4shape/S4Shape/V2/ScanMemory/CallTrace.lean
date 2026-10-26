import S4Shape.V2.ScanMemory.SilentSteps
import S4Shape.V2.ScanMemory.EmitTrace
import S4Shape.Callee.Calls

-- @ref LLP 0002.003#118-s4-the-route — lift the actual callee byte trace through allocation and result assignment.
namespace S4Shape.V2.ScanMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation

theorem call_trace (setup : S4Shape.Callee.CallSetup p fn caller base)
    (trace : Trace base.state stopped.state ws)
    (returned : returnValues stopped values = .ok (.next resumed)) :
    Trace caller.state resumed.state ws := by
  have entry := Frames.prepareCall_preserves p {caller with todo := setup.rest}
    {base with todo := [.stmt fn.body]} setup.destinations setup.name setup.arguments setup.prepared
  have last := Frames.returnValues_preserves stopped resumed values returned
  simpa only [List.nil_append,List.append_nil] using
    (silent_trace entry.1 entry.2.1 entry.2.2.1).trans
      (trace.trans (silent_trace last.1 last.2.1 last.2.2.1))

theorem emit_call_traces
    (setup : S4Shape.Callee.PreparedPair shapeProgram LaserFragment.fn_933 shapeEmit EmitPre c d)
    (runs : PairedRuns LaserFragment.fn_933 shapeEmit setup.entry.af setup.entry.av
      setup.entry.frozen setup.entry.variant)
    (returnedF : returnValues runs.frozenExit runs.frozenValues = .ok (.next resumedF))
    (returnedV : returnValues runs.variantExit runs.variantValues = .ok (.next resumedV)) :
    ∃ ws, Trace c.state resumedF.state ws ∧ Trace d.state resumedV.state ws := by
  let i := setup.entry
  obtain ⟨ws,frozen,variant⟩ := emit_store_traces i.af i.av i.frozen i.variant
    i.pre i.entries i.same i.contract i.pools runs
  exact ⟨ws,call_trace setup.frozen frozen returnedF,call_trace setup.variant variant returnedV⟩

#print axioms emit_call_traces
end S4Shape.V2.ScanMemory
