import SInline.ScanDetachedRuns
import SInline.ScanProjection

-- @ref LLP 0002.003#118-s4-the-route — keep the inline target helper's real stack, restoring only the isolated frozen run; this avoids imposing V2's stricter closed-control syntax on the optimized ident helper.
namespace SInline.ScanDetached
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape S4Shape.Callee
open S4Shape.V2 ScanJoint.Sites
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
theorem Call.restore_source {writes : EntryInput → Config → Addr → Prop}
    (call : Call o fn vn P c d) {entry : Config}
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (live : LiveFrame inlineScan d)
    (cumulative : Effect inlineScan entry d (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (refines : Callee.FunctionRefines inlineProgram fn vn P writes mutable)
    (lookupV : inlineProgram.function call.variantSetup.name = .ok vn) (noInouts : inoutNames vn = [])
    (closedF : ClosedBodies lexerS3 allowed) (bodyF : FlowTasks allowed [.stmt fn.body])
    (outsideF : Outside allowed call.frozenBase.callers)
    (footprint : writes o.af call.entry.frozen = actualWrites) :
    Nonempty (Runs o fn vn call.frozenBase call.variantBase actualWrites mutable) := by
  let i := call.entry
  have detachedV : i.variant = detached call.variantBase := call.variant
  have detachedF : i.frozen = detached call.frozenBase := call.frozen
  have emptyCells : ∀ cell, ¬ i.entries.cells.owns cell := by
    intro cell owned
    have visible := i.entries.cells.publicOnly cell owned
    rcases visible with ⟨saved,member,_,_,_⟩ | ⟨name,member,_,_,_⟩
    · simpa only [i,call.frozen,detached,List.not_mem_nil] using member
    · have no : inoutNames fn = [] := by
        unfold inoutNames
        rw [←i.entries.parameterModes]
        change inoutNames vn = []
        exact noInouts
      simpa only [no,List.not_mem_nil] using member
  have oldBounds : ∀ saved ∈ call.variantBase.callers, ∀ b ∈ saved.frame.bindings, b.cell < d.state.nextCell := by
    intro saved member b owned
    rw [call.variantSetup.callers] at member
    rcases List.mem_cons.mp member with rfl | member
    · exact (live.bounds b owned).1
    · rw [cumulative.2.1] at member
      have oldMember : saved ∈ o.variant.callers := by simpa only [originFrame,Projection.config] using member
      have prior := o.entries.variantCallerBounds saved oldMember b owned
      rw [originFrame] at prior
      exact Nat.lt_of_lt_of_le prior cumulative.2.2.1
  let entries : EntryPair fn vn (Public i.af) i.frozen call.variantBase := {
    i.entries with
    variantReady := call.variantReady
    variantBindings := call.variantSetup.bindings
    variantBufferDistinct := by simpa only [detachedV,detached] using i.entries.variantBufferDistinct
    formals := by simpa only [detachedV,detached] using i.entries.formals
    buffers := by simpa only [detachedV,detached] using i.entries.buffers
    constants := by simpa only [detachedV,detached] using i.entries.constants
    variantPrivateFresh := by
      intro saved member b owned e memberE _
      have lower := oldBounds saved member b owned
      have upper := call.variantSetup.no_inout_fresh lookupV noInouts e memberE
      omega
    variantCallerBounds := fun saved member b owned => Nat.lt_of_lt_of_le (oldBounds saved member b owned) call.variantSetup.nextCell_mono
    cells := { i.entries.cells with
      inouts := by simpa only [detachedV,detached] using i.entries.cells.inouts
      bounds := by intro cell owned; exact False.elim (emptyCells cell owned)
      values := by intro cell owned; exact False.elim (emptyCells cell owned)
      variantSeparation := by intro b member cell owned _; exact False.elim (emptyCells cell owned) }
    aliases := by simpa only [AliasEqual,detachedV,detached] using i.entries.aliases
    memory := by simpa only [detachedV,detached,PublicEqual] using i.entries.memory }
  obtain ⟨values,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,exit_⟩ :=
    refines i.af i.av i.frozen call.variantBase i.pre entries
      (by simpa only [detachedV,detached] using i.same)
      (by simpa only [detachedV,detached] using i.contract)
      (by simpa only [detachedV,detached,Callee.PoolsReady] using i.pools)
  have inputF : i.af = o.af := call.inputF
  have inputV : i.av = o.av := call.inputV
  have emptyF : i.frozen.todo = [] := by rw [call.frozen]; exact call.frozenSetup.empty
  have insideF : ClosedStack allowed {i.frozen with todo := .stmt fn.body :: i.frozen.todo} := by
    refine ⟨by simpa only [emptyF] using bodyF,?_⟩
    simp [i,call.frozen,detached]
  have startF : stackSuffix call.frozenBase.callers i.frozen = call.frozenBase := by rw [call.frozen]; exact stack_detached _
  have effectF := effect_stack (suffix := call.frozenBase.callers) exit_.2.2.2.1
  rw [startF] at effectF
  have fp : writes i.af i.frozen = actualWrites := by rw [call.inputF]; exact footprint
  rw [fp] at effectF
  have effectV := exit_.2.2.2.2
  rw [fp] at effectV
  refine ⟨⟨values,stackSuffix call.frozenBase.callers t,u,n,k,
    ?_,runV,?_,inputV ▸ safeV,?_,inputV ▸ immutableV,?_,effectF,effectV⟩⟩
  · simpa only [startF] using segment_stack closedF insideF outsideF runF
  · have lifted := safe_stack closedF insideF outsideF runF.path safeF
    change AccessSafe lexerS3 i.af n {stackSuffix call.frozenBase.callers i.frozen with todo := .stmt fn.body :: i.frozen.todo} at lifted
    simpa only [startF,emptyF,call.frozenSetup.empty,inputF] using lifted
  · simpa only [i,call.frozen,detached,stackSuffix,call.inputF] using immutableF
  · simpa only [i,call.inputF,PublicEqual,stackSuffix] using exit_.1

#print axioms Call.restore_source
end SInline.ScanDetached
