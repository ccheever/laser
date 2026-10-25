import Validator.Showcase.LexerCore.RootStructural.Advance
import Validator.Showcase.LexerCore.RootStructural.Success
import Validator.Showcase.LexerCore.RootStructural.Finish

/-!
[inferred] Owned prefix: RootStructural/. First/second classification, attribute clear,
budgeted newline and the strict base advance are composed as actual finite paths.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — independent root composition stage.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit
open Hoare Structural
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

theorem structural_success_step (a : EntryInput) (helpers : HelperSummaries a) :
    StructuralCorrect a := by
  intro c l s count savedDepth refusal badCol ready zero
  subst refusal
  have original := ready
  rcases ready with ⟨facts,current,nref,line,base,stack,saved,savedBound,refBound,badLower,badUpper,
    seen,depth,noSeen,successLedger,recoveryLedger,credit,inputs,todo⟩
  rcases facts with ⟨header,inside,basePos,posFinish,finishNext,nextBound,advanced,nonspace,noncomment,lineInputs⟩
  have finishRead : Inputs c [("end@5725",u64 l.finish)] := by
    intro nv hn
    have eq := List.mem_singleton.mp hn
    subst nv
    exact lineInputs _ (by simp)
  have refusalRead : Inputs c [("refusal@6753",u32 0)] := by
    intro nv hn
    have eq := List.mem_singleton.mp hn
    subst nv
    exact inputs _ (by simp)
  let d := {c with todo := .stmt advance :: marker l.header.s.base a.n}
  obtain ⟨m,hrec,erec,cm,sm,kept⟩ := recovery_success_checked a helpers d s count l.pos l.finish
    (current_todo current _) stack (by omega) (by omega) finishRead refusalRead (by simpa using credit)
  have p1 : Path a c m := by
    have path := path_of_checked hrec erec
    change Path a {c with todo := recoveryTasks l.header.s.base a.n} m at path
    rwa [Split.restore_todo todo] at path
  have mTodo : m.todo = .stmt advance :: marker l.header.s.base a.n := normal_todo hrec
  have nextRead : Inputs m [("next@5638",u64 l.next),("consumed@5293",u64 a.n)] := by
    intro nv hm
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact (kept "next@5638" (by simp [keep]) (by decide)).trans (lineInputs ("next@5638",u64 l.next) (by simp))
    · exact (kept "consumed@5293" (by simp [keep]) (by decide)).trans (lineInputs ("consumed@5293",u64 a.n) (by simp))
  let e := {m with todo := marker l.header.s.base a.n}
  have paid := stack_mono_paid sm (show l.pos ≤ l.next by omega) nextBound
  obtain ⟨v,hadv,eadv,cv,sv,consumed⟩ := advance_checked a e (newlined s) count l.next (current_todo cm _) paid nextBound nextRead
  have p2 : Path a m v := by
    have path := path_of_checked (writes := rootWrites a) hadv (eadv.weaken (fun _ h => False.elim h))
    change Path a {m with todo := .stmt advance :: marker l.header.s.base a.n} v at path
    rwa [Split.restore_todo mTodo] at path
  have vTodo : v.todo = marker l.header.s.base a.n := normal_todo hadv
  let w := {v with todo := headTasks (some [a.n-l.header.s.base])}
  have nextStep := CoreRules.step_loopNext lexerS3 {v with todo := outerRest}
    (prep := prep) (cond := condition) (ann := annotation) (body := body) (rank := [a.n-l.header.s.base])
  have stepActual : step lexerS3 v = .next w := by
    change step lexerS3 {v with todo := marker l.header.s.base a.n} = .next w at nextStep
    rwa [Split.restore_todo vTodo] at nextStep
  have p3 : Path a v w := Split.Path.todoStep a cv.2.1 stepActual
  refine ⟨w,p1.trans (p2.trans p3),?_⟩
  apply progressed_of_success a c w l s count savedDepth badCol original
  · exact current_todo cv _
  · exact sv
  · exact consumed
  · rfl

#print axioms structural_success_step
end Validator.Showcase.FragmentV1.Lexer.RootSplit
