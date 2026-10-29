import S6.LexSpans.LineJoint
import S6.LexSpans.NextSource
import Validator.Showcase.LexerCore.RootPhysical.Front

/-!
[inferred] Pair the frozen first-half grouping and the source line increment,
physical search and next binding. Every intermediate root view is constructed
from actual paths; the resulting trim arguments are the machine's real reads.
-- @ref LLP 0002.003.001#8-the-s6-pilot — assemble the first root line segment without a completion premise.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def firstHalfSource : List Surface.Stmt := lineSource ++
  [.annotatedLoop physicalCondition physicalInvariants physicalRank physicalBody,.binding false "next" none nextExpr]

theorem first_half_joint (view : RootView a c source current count)
    (line : current.line ≤ current.base) (inside : current.base < a.n) :
    ∃ t final physical, RootPhysical.SegmentRun a RootPhysical.firstHalf c .normal t ∧
      current.base ≤ physical ∧ physical ≤ a.n ∧ current.base < RootPhysical.nextValue a physical ∧
      RootView a t final (RootPhysical.raised current) count ∧
      RootPhysical.Ready a (RootPhysical.raised current) count
        [("next@5638",u64 (RootPhysical.nextValue a physical)),("$callArgument67",u64 current.base),("$callArgument68",u64 physical)] t ∧
      ScanLine.Prefix fullLayouts fullProgram firstHalfSource source .normal final ∧
      machineRead final.context final.loans "physical_end" = .ok (Val.nat .size physical) ∧
      machineRead final.context final.loans "next" = .ok (Val.nat .size (RootPhysical.nextValue a physical)) := by
  let rest : Validator.Showcase.FragmentV1.Stmt :=
    .seq (.seq RootPhysical.physicalLoop RootPhysical.nextSetup) RootPhysical.callSetup
  obtain ⟨m,lineRun,lineView,lineSourcePath,lineHeader,search⟩ := line_joint
    (view.with_todo (todo := .stmt rest::c.todo)) line inside
  let middle := {m with todo := .stmt RootPhysical.nextSetup::.stmt RootPhysical.callSetup::c.todo}
  obtain ⟨p,scope,physical,physicalRun,frameP,effectP,lower,upper,physicalHeader,localP,heapP,stopping,sourceLoop,readsP⟩ :=
    physical_loop_joint a middle (lineScope source current) current.base search lineHeader lineView.heap inside
  have callersP : p.callers = middle.callers := by cases physicalRun.segment <;> assumption
  have afterPhysical := ((lineView.with_todo (todo := middle.todo)).read frameP callersP effectP).local
    localP (by decide) (by decide) (by decide) (by
      intro name member
      simp [parameterNames] at member
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp)
  have physReady : RootPhysical.Ready a (RootPhysical.raised current) count [("physical_end@5453",u64 physical)] p := by
    refine ⟨afterPhysical.ir,?_⟩
    intro pair member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact afterPhysical.irConsumed _ (by simp)
    · exact readsP _ (by simp)
  obtain ⟨q,nextRun,nextReady⟩ := RootPhysical.next_setup a (RootPhysical.raised current) count physical upper
    {p with todo := .stmt RootPhysical.callSetup::c.todo} (RootPhysical.ready_stable _ _ physReady)
  obtain ⟨t,callRun,ready⟩ := RootPhysical.call_setup a (RootPhysical.raised current) count physical
    {q with todo := c.todo} (RootPhysical.ready_stable _ _ nextReady)
  have physicalSegment : RootPhysical.SegmentRun a RootPhysical.physicalLoop middle .normal p :=
    RootPhysical.SegmentRun.of_read physicalRun frameP effectP (by intro name member; simp [RootPhysical.rootParams] at member; rcases member with rfl | rfl <;> simp [RootPhysical.keep])
  have segment : RootPhysical.SegmentRun a RootPhysical.firstHalf c .normal t :=
    lineRun.seq ((physicalSegment.seq nextRun).seq callRun)
  have finalHeap : Joint.Entry.heap t scope :=
    ⟨callRun.effect.memory.trans (nextRun.effect.memory.trans afterPhysical.heap.1),
      callRun.effect.initialized.trans (nextRun.effect.initialized.trans afterPhysical.heap.2)⟩
  have consumed : Inputs t [("consumed@5293",u64 a.n)] := by
    intro pair member
    cases List.mem_singleton.mp member
    exact ready.2 _ (by simp)
  have beforeBinding := afterPhysical.at_ir ready.1 consumed finalHeap
  let final := nextScope a scope physical
  have bindingEffect : S6.ScanLine.LocalEffect ["next"] scope final := S6.ScanLine.LocalEffect.bind (by simp)
  have finalView : RootView a t final (RootPhysical.raised current) count := beforeBinding.local bindingEffect
    (by decide) (by decide) (by decide) (by
      intro name member
      simp [parameterNames] at member
      rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp)
  have nextPath := next_source physicalHeader upper
  have sourcePath : ScanLine.Prefix fullLayouts fullProgram firstHalfSource source .normal final :=
    lineSourcePath.append (sourceLoop.append nextPath)
  have progress : current.base < RootPhysical.nextValue a physical := by
    unfold RootPhysical.nextValue
    split <;> omega
  exact ⟨t,final,physical,segment,lower,upper,progress,finalView,ready,sourcePath,
    (bindingEffect.machineRead (by decide)).trans physicalHeader.read,
    read_bind_scalar (physicalHeader.params.locals "next" (by decide))⟩

#print axioms first_half_joint
end S6.LexSpans
