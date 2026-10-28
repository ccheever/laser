import S6.LexSpans.SourceHeader
import S6.LexSpans.PhysicalJoint
import Validator.Showcase.LexerCore.RootPhysical.Scalar

/-!
[inferred] Pair the real line prelude, retaining the move-to-front State and
the fresh physical_end local. Both sides then satisfy the physical-loop entry.
-- @ref LLP 0002.003.001#8-the-s6-pilot — enter the actual root line body from its shared header.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 10000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem line_joint (view : RootView a c source current count)
    (lineBound : current.line ≤ current.base) (inside : current.base < a.n) :
    ∃ t, RootPhysical.SegmentRun a RootPhysical.lineInit c .normal t ∧
      RootView a t (lineScope source current) (RootPhysical.raised current) count ∧
      ScanLine.Prefix fullLayouts fullProgram lineSource source .normal (lineScope source current) ∧
      PhysicalSource a (lineScope source current) current.base ∧
      RootPhysical.SearchInv a t.state.mem current.base t.frame t.state current.base := by
  have ready : RootPhysical.Ready a current count [] c := ⟨view.ir,view.irConsumed⟩
  obtain ⟨t,run,after⟩ := RootPhysical.line_initialization a current count lineBound inside c ready
  have hn : a.n ≤ 16777214 := view.ir.1.1.1.1
  have effect := line_effect view.fields
  have params := line_parameters view.params view.fields
  have fields := line_state view.fields
  have schemaRaised : Schema.StateOK (raisedScope source current) :=
    Schema.state_put_ok view.schema view.fields (by decide : "line" ∈ stateNames)
  have schema : Schema.StateOK (lineScope source current) := by
    obtain ⟨actual,read,plain⟩ := schemaRaised
    exact ⟨actual,(read_bind_other (by decide : "s" ≠ "physical_end")).trans read,plain⟩
  have heap : Joint.Entry.heap t (lineScope source current) :=
    ⟨(run.effect.memory.trans view.heap.1).trans (congrArg State.mem effect.heap).symm,
      (run.effect.initialized.trans view.heap.2).trans (congrArg State.initialized effect.heap).symm⟩
  have irConsumed : Inputs t [("consumed@5293",u64 a.n)] := by
    intro pair member
    cases List.mem_singleton.mp member
    exact after.2 _ (by simp)
  have writableState : ((lineScope source current).readonly.contains "s" || (lineScope source current).loans.contains "s") = false := by
    simpa [lineScope,raisedScope,ScanLine.bind,putField] using view.writableState
  have writableCount : ((lineScope source current).readonly.contains "count" || (lineScope source current).loans.contains "count") = false :=
    effect.allowed (by decide) view.writableCount
  have rootView : RootView a t (lineScope source current) (RootPhysical.raised current) count :=
    ⟨after.1,params,fields,schema,irConsumed,(effect.machineRead (by decide)).trans view.countRead,
      (effect.machineRead (by decide)).trans view.consumed,writableState,writableCount,effect.allowed (by decide) view.writableConsumed,heap⟩
  have free := view.params.locals "physical_end" (by decide)
  have cursorRead : machineRead (lineScope source current).context (lineScope source current).loans "physical_end" =
      .ok (Val.nat .size current.base) := read_bind_scalar free
  have sourceView := SourceView.of_shared (RootPhysical.root_source after.1.1) params.source heap.2
  have cursorWritable : ((lineScope source current).readonly.contains "physical_end" ||
      (lineScope source current).loans.contains "physical_end") = false := writable_bind_mutable free
  have search : RootPhysical.SearchInv a t.state.mem current.base t.frame t.state current.base := by
    refine ⟨RootPhysical.root_source after.1.1,after.1.2.1.shape,after.1.2.1.distinct,rfl,Nat.le_refl _,by omega,?_⟩
    intro pair member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact after.2 _ (by simp)
    · exact after.1.2.2.2.2.1 _ (by simp)
  exact ⟨t,run,rootView,line_source view.fields view.writableState
    (by change current.line+1 ≤ 4294967295; omega),⟨params,sourceView,cursorRead,cursorWritable⟩,search⟩

#print axioms line_joint
end S6.LexSpans
