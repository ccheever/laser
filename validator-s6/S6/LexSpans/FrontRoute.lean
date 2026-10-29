import S6.LexSpans.FrontSpace
import S6.LexSpans.BlankJoint
import S6.LexSpans.RootPrefix

/-!
[inferred] Compose whitespace and blank/comment routing in the frozen IR's
original sequence grouping. The nonblank indent computation is still an IR
initializer; its source binding occurs in the following snapshot stage.
-- @ref LLP 0002.003.001#8-the-s6-pilot — close the physical-line route without rearranging a source Scope.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def routeSource : List Surface.Stmt := [
  .letMut "tab" (.boolean false),.annotatedLoop spaceCondition spaceInvariants spaceRank spaceBody,
  .branch blankCondition blankBody []]

theorem route_joint (helpers : Joint.HelpersReady) (view : RootView a c source current count)
    (finish next : Nat) (ordered : current.base ≤ finish) (bound : finish ≤ a.n) (nextBound : next ≤ a.n)
    (ready : RootPhysical.Ready a current count [("next@5638",u64 next),("end@5725",u64 finish),
      ("pos@5780",u64 current.base),("$initializer72",.bool false)] c)
    (posRead : machineRead source.context source.loans "pos" = .ok (Val.nat .size current.base))
    (endRead : machineRead source.context source.loans "end" = .ok (Val.nat .size finish))
    (nextRead : machineRead source.context source.loans "next" = .ok (Val.nat .size next))
    (posWritable : (source.readonly.contains "pos" || source.loans.contains "pos") = false) :
    ∃ t final flag, RootPhysical.SegmentRun a RootPhysical.routeTail c (if flag then .continueLoop else .normal) t ∧
      RootView a t final (if flag then {current with base := next} else current) count ∧
      ScanLine.Prefix fullLayouts fullProgram routeSource source (if flag then .continueLoop else .normal) final ∧
      ((flag = true ∧ RootPhysical.Ready a {current with base := next} count [] t) ∨
       (flag = false ∧ ∃ pos tab,
          current.base ≤ pos ∧ pos < finish ∧ spaceByte (byteAt a t.state.mem pos) = false ∧
          ¬(byteAt a t.state.mem pos = 47 ∧ byteAt a t.state.mem (pos+1) = 47) ∧
          RootPhysical.Ready a current count (("$initializer112",u64 (pos-current.base))::RootPhysical.lineLocals pos finish next tab) t ∧
          SpaceSource a final pos finish tab ∧
          machineRead final.context final.loans "next" = .ok (Val.nat .size next))) := by
  let tabBase := {c with todo := .stmt (.seq RootPhysical.spaceLoop RootPhysical.blankBranch)::.stmt RootPhysical.indentSetup::c.todo}
  obtain ⟨m,tabRun,tabView,tabReady,tabHeader,tabSource⟩ := tab_joint (view.with_todo (todo := tabBase.todo)) finish next
    (RootPhysical.ready_stable _ _ ready) posRead endRead posWritable
  let spaceBase := {m with todo := .stmt RootPhysical.blankBranch::.stmt RootPhysical.indentSetup::c.todo}
  obtain ⟨p,middle,pos,tab,spaceRun,spaceView,lower,upper,stopped,spaceReady,spaceHeader,spaceSource,spaceEffect⟩ :=
    space_root_joint helpers (tabView.with_todo (todo := spaceBase.todo)) finish next ordered bound
      (RootPhysical.ready_stable _ _ tabReady) tabHeader
  have nextMiddle : machineRead middle.context middle.loans "next" = .ok (Val.nat .size next) :=
    (spaceEffect.machineRead (by decide)).trans ((read_bind_other (by decide : "next" ≠ "tab")).trans nextRead)
  let blankBase := {p with todo := .stmt RootPhysical.indentSetup::c.todo}
  obtain ⟨q,flag,blankRun,blankView,blankReady,blankSource,nonblank⟩ := blank_joint helpers
    (spaceView.with_todo (todo := blankBase.todo)) spaceHeader upper bound nextBound
      (RootPhysical.ready_stable _ _ spaceReady) nextMiddle
  cases hf : flag with
  | true =>
    have continuedBlank : RootPhysical.SegmentRun a RootPhysical.blankBranch blankBase .continueLoop q := by
      simpa only [hf,ite_true] using blankRun
    have segment : RootPhysical.SegmentRun a RootPhysical.routeTail c .continueLoop q := by
      have early : RootPhysical.SegmentRun a (.seq RootPhysical.tabSetup (.seq RootPhysical.spaceLoop RootPhysical.blankBranch))
          {c with todo := .stmt RootPhysical.indentSetup::c.todo} .continueLoop q := by
        exact tabRun.seq (spaceRun.seq continuedBlank)
      exact early.seq_exit (by decide)
    have sourcePath : ScanLine.Prefix fullLayouts fullProgram routeSource source .continueLoop (blankScope middle next true) :=
      tabSource.append (spaceSource.append (by simpa only [hf,ite_true] using blankSource))
    exact ⟨q,blankScope middle next true,true,segment,by simpa only [hf,ite_true] using blankView,sourcePath,
      Or.inl ⟨rfl,RootPhysical.ready_forget (by simpa only [hf,ite_true] using blankReady)⟩⟩
  | false =>
    have notblank := nonblank (by simpa only [hf])
    have sourceFinal : blankScope middle next false = middle := rfl
    obtain ⟨t,indentRun,indentReady⟩ := RootPhysical.indent_setup a current count pos finish next tab lower (by omega)
      {q with todo := c.todo} (RootPhysical.ready_stable _ _ (by simpa only [hf,Bool.false_eq_true,ite_false] using blankReady))
    have run : RootPhysical.SegmentRun a RootPhysical.routeTail c .normal t := by
      have normalBlank : RootPhysical.SegmentRun a RootPhysical.blankBranch blankBase .normal q := by
        simpa only [hf,Bool.false_eq_true,ite_false] using blankRun
      exact (tabRun.seq (spaceRun.seq normalBlank)).seq indentRun
    have beforeIndent : RootView a q middle current count := by simpa only [hf,Bool.false_eq_true,ite_false,sourceFinal] using blankView
    have consumed : Inputs t [("consumed@5293",u64 a.n)] := by
      intro pair member
      cases List.mem_singleton.mp member
      exact indentReady.2 _ (by simp)
    have finalView := beforeIndent.pure_ir indentReady.1 consumed indentRun.effect.memory indentRun.effect.initialized
    have sourcePath : ScanLine.Prefix fullLayouts fullProgram routeSource source .normal middle :=
      tabSource.append (spaceSource.append (by simpa only [hf,Bool.false_eq_true,ite_false,sourceFinal] using blankSource))
    have sameMemory : t.state.mem = p.state.mem := indentRun.effect.memory.trans blankRun.effect.memory
    have spaceFalse : spaceByte (byteAt a t.state.mem pos) = false := by
      rcases stopped with equal | space
      · omega
      · simpa only [byteAt,sameMemory] using space
    have noComment : ¬(byteAt a t.state.mem pos = 47 ∧ byteAt a t.state.mem (pos+1) = 47) := by
      simpa only [byteAt,indentRun.effect.memory] using notblank.2
    exact ⟨t,middle,false,run,finalView,sourcePath,Or.inr ⟨rfl,pos,tab,lower,notblank.1,spaceFalse,noComment,indentReady,spaceHeader,nextMiddle⟩⟩

#print axioms route_joint
end S6.LexSpans
