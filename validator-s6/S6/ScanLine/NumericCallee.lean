import S6.ScanLine.Plain.Machine
import S6.ScanLine.CalleeSpec
import S6.ScanLine.HeapFields

/-!
[inferred] A supplied normal joint composes with an existing read-only S3
specification and the generic unsigned kind invariant. The source heap is
recovered exactly, including IR-private fields. No helper joint is proved.
-- @ref LLP 0002.003.001#8-the-s6-pilot — local numeric and footprint adapter.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000

theorem numeric_callee_spec {Q : Nat → Config → Prop}
    (normal : Joint.Normal fn surface entryContract) (a : EntryInput) (c : Config) (entry : Scope)
    (ready : FrameReady fn c) (contract : entryContract a {c with callers := stoppedCallers c.callers} entry)
    (signature : surface.result = some (.int kind)) (kindOK : Plain.unsignedKind kind = true)
    (plain : Plain.ContextOK entry.context) (code : Plain.bodyOK surface.body = true)
    (heap : Joint.Entry.heap c entry)
    (specification : ∃ values t,
      Checked lexerS3 a fn.body {c with callers := stoppedCallers c.callers} .returned values t ∧
      ∃ n, values = [.bits kind.width (BitVec.ofNat kind.width.bits n)] ∧ Q n t ∧
        Effect fn {c with callers := stoppedCallers c.callers} t (fun _ => False)) :
    ∃ (n : Nat) (t : Config) (final : Scope),
      Checked lexerS3 a fn.body c .returned [.bits kind.width (BitVec.ofNat kind.width.bits n)] {t with callers := c.callers} ∧
      t.frame = c.frame ∧ Q n t ∧
      Effect fn c {t with callers := c.callers} (fun _ => False) ∧
      BodyPath fullLayouts fullProgram surface.body entry (.returned (Val.nat kind n)) final ∧
      final.context.heap = entry.context.heap := by
  obtain ⟨values,t,result,final,checked,frame,callers,body,_,returns,shared,post⟩ :=
    normal_with_spec normal ready contract specification
  obtain ⟨n,valuesEq,extra,effect⟩ := post
  subst values
  have sourceBody : BodyPath fullLayouts fullProgram surface.body entry (.returned result) final := by
    simpa only [Joint.bodyFlow,signature] using body
  have resultEq := Plain.numeric_value plain code sourceBody kindOK returns
  subst result
  have actualEffect : Effect fn c {t with callers := c.callers} (fun _ => False) := ⟨frame,rfl,effect.2.2⟩
  have memory : final.context.heap.mem = entry.context.heap.mem := by
    rw [←shared.1]
    exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).1).trans heap.1
  have initialized : final.context.heap.initialized = entry.context.heap.initialized := by
    rw [←shared.2.1]
    exact (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).2).trans heap.2
  exact ⟨n,t,final,checked,frame,extra,actualEffect,sourceBody,
    heap_eq (body_heap_private sourceBody) memory initialized⟩

#print axioms numeric_callee_spec
end S6.ScanLine
