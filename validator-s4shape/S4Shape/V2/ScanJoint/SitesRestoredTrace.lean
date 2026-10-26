import S4Shape.V2.ScanJoint.SitesNumberInvocation

-- @ref LLP 0002.003#118-s4-the-route — transport the common typed store list from the same detached helper execution to its restored actual callers.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

theorem DetachedCall.restored_stores
    {writes : EntryInput → Config → Addr → Prop}
    (call : DetachedCall o fn fn P c d)
    (runs : RestoredRuns o fn fn call.frozenBase call.variantBase actualWrites mutable)
    (traced : HelperTrace.TracedRefines shapeProgram fn P writes mutable)
    (body : FlowTasks helperAllowed [.stmt fn.body])
    (outsideF : Outside helperAllowed call.frozenBase.callers)
    (outsideV : Outside helperAllowed call.variantBase.callers) :
    ∃ ws, ScanMemory.Trace call.frozenBase.state runs.frozenExit.state ws ∧
      ScanMemory.Trace call.variantBase.state runs.variantExit.state ws := by
  obtain ⟨chosen⟩ := traced call.entry
  have emptyF := call.frozenSetup.empty
  have emptyV := call.variantSetup.empty
  have insideF : ClosedStack helperAllowed {call.entry.frozen with todo := .stmt fn.body :: call.entry.frozen.todo} := by
    rw [call.frozen]
    exact ⟨by simpa only [detached,emptyF] using body,by simp [detached]⟩
  have insideV : ClosedStack helperAllowed {call.entry.variant with todo := .stmt fn.body :: call.entry.variant.todo} := by
    rw [call.variant]
    exact ⟨by simpa only [detached,emptyV] using body,by simp [detached]⟩
  have first := segment_stack frozen_helper_bodies insideF outsideF chosen.frozenRun
  have second := segment_stack variant_helper_bodies insideV outsideV chosen.variantRun
  rw [call.frozen,stack_detached] at first
  rw [call.variant,stack_detached] at second
  have equalF := ScanMemory.ControlOrder.returned_segment_unique runs.frozenRun first
  have equalV := ScanMemory.ControlOrder.returned_segment_unique runs.variantRun second
  obtain ⟨ws,storesF,storesV⟩ := chosen.stores
  refine ⟨ws,?_,?_⟩
  · simpa only [equalF,stackSuffix,call.frozen,detached] using storesF
  · simpa only [equalV,stackSuffix,call.variant,detached] using storesV

#print axioms DetachedCall.restored_stores
end S4Shape.V2.ScanJoint.Sites
