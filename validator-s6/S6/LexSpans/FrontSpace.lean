import S6.LexSpans.FrontTrim
import S6.LexSpans.SpaceJoint

/-!
[inferred] Bind tab in the actual root Scope, pair the leading-space loop and
retain the source cursor and tab read needed by blank/indentation routing.
-- @ref LLP 0002.003.001#8-the-s6-pilot — compose the root whitespace stage with all source permissions.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def tabStageScope (source : Scope) : Scope := bind source "tab" true (.bool false)

theorem tab_joint (view : RootView a c source current count) (finish next : Nat)
    (ready : RootPhysical.Ready a current count [("next@5638",u64 next),("end@5725",u64 finish),
      ("pos@5780",u64 current.base),("$initializer72",.bool false)] c)
    (posRead : machineRead source.context source.loans "pos" = .ok (Val.nat .size current.base))
    (endRead : machineRead source.context source.loans "end" = .ok (Val.nat .size finish))
    (posWritable : (source.readonly.contains "pos" || source.loans.contains "pos") = false) :
    ∃ t, RootPhysical.SegmentRun a RootPhysical.tabSetup c .normal t ∧
      RootView a t (tabStageScope source) current count ∧
      RootPhysical.Ready a current count (RootPhysical.lineLocals current.base finish next false) t ∧
      SpaceSource a (tabStageScope source) current.base finish false ∧
      ScanLine.Prefix fullLayouts fullProgram [.letMut "tab" (.boolean false)] source .normal (tabStageScope source) := by
  obtain ⟨t,run,readyT⟩ := RootPhysical.tab_setup a current count next finish c ready
  have heap : Joint.Entry.heap t source :=
    ⟨run.effect.memory.trans view.heap.1,run.effect.initialized.trans view.heap.2⟩
  have consumed : Inputs t [("consumed@5293",u64 a.n)] := by
    intro nv member
    cases List.mem_singleton.mp member
    exact readyT.2 _ (by simp)
  have effect : S6.ScanLine.LocalEffect ["tab"] source (tabStageScope source) := S6.ScanLine.LocalEffect.bind (by simp)
  have after := (view.at_ir readyT.1 consumed heap).local effect (by decide) (by decide) (by decide) (by
    intro name member
    simp [parameterNames] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp)
  have free := view.params.locals "tab" (by decide)
  have sourceView := (SourceView.of_shared (RootPhysical.root_source view.ir.1) view.params.source view.heap.2).bind
    (name := "tab") (mutable_ := true) (value := .bool false) (by decide)
  exact ⟨t,run,after,readyT,
    ⟨after.params,sourceView,(read_bind_other (by decide : "pos" ≠ "tab")).trans posRead,
      (read_bind_other (by decide : "end" ≠ "tab")).trans endRead,read_bind_bool free,
      by simpa [tabStageScope,ScanLine.bind] using posWritable,writable_bind_mutable free⟩,
    ScanLine.Prefix.letMut ExprPath.boolean ScanLine.Prefix.nil⟩

theorem space_root_joint (helpers : Joint.HelpersReady) (view : RootView a c source current count)
    (finish next : Nat) (ordered : current.base ≤ finish) (bound : finish ≤ a.n)
    (ready : RootPhysical.Ready a current count (RootPhysical.lineLocals current.base finish next false) c)
    (header : SpaceSource a source current.base finish false) :
    ∃ t final pos tab, RootPhysical.SegmentRun a RootPhysical.spaceLoop c .normal t ∧
      RootView a t final current count ∧ current.base ≤ pos ∧ pos ≤ finish ∧
      (pos = finish ∨ spaceByte (byteAt a t.state.mem pos) = false) ∧
      RootPhysical.Ready a current count (RootPhysical.lineLocals pos finish next tab) t ∧
      SpaceSource a final pos finish tab ∧
      ScanLine.Prefix fullLayouts fullProgram [.annotatedLoop spaceCondition spaceInvariants spaceRank spaceBody]
        source .normal final ∧ S6.ScanLine.LocalEffect ["pos","tab"] source final := by
  have search : SpaceIR.Inv a c.state.mem current.base finish c.frame c.state current.base := by
    refine ⟨RootPhysical.root_source ready.1.1,ready.1.2.1.shape,ready.1.2.1.distinct,rfl,Nat.le_refl _,ordered,bound,false,?_⟩
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl <;> exact ready.2 _ (by simp [RootPhysical.lineLocals])
  obtain ⟨t,final,pos,tab,checked,frame,effect,lower,upper,finalHeader,localEffect,heap,stopped,sourceLoop,reads⟩ :=
    space_loop_joint helpers a c source current.base finish false search header
      (ready.2 ("tab@5805",.bool false) (by simp [RootPhysical.lineLocals])) view.heap
  have callers : t.callers=c.callers := by cases checked.segment <;> assumption
  have run : RootPhysical.SegmentRun a RootPhysical.spaceLoop c .normal t :=
    RootPhysical.SegmentRun.of_read checked frame effect (by intro name member; simp [RootPhysical.rootParams] at member; rcases member with rfl | rfl <;> simp [RootPhysical.keep])
  have afterView := (view.read frame callers effect).local localEffect (by decide) (by decide) (by decide) (by
    intro name member
    simp [parameterNames] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp)
  have afterReady : RootPhysical.Ready a current count (RootPhysical.lineLocals pos finish next tab) t := by
    refine ⟨afterView.ir,?_⟩
    intro nv member
    simp only [RootPhysical.lineLocals,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl | rfl | rfl
    · exact afterView.irConsumed _ (by simp)
    · rw [frame]
      exact (effect.1.2.2.2.2.2 "next@5638" (by simp [RootPhysical.keep])).trans (ready.2 ("next@5638",u64 next) (by simp [RootPhysical.lineLocals]))
    · exact reads _ (by simp)
    · exact reads _ (by simp)
    · exact reads _ (by simp)
  exact ⟨t,final,pos,tab,run,afterView,lower,upper,stopped,afterReady,finalHeader,sourceLoop,localEffect⟩

#print axioms tab_joint
#print axioms space_root_joint
end S6.LexSpans
