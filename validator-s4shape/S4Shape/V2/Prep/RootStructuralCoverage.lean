import S4Shape.V2.Prep.RootSuccessCoverage

-- @ref LLP 0002.003#118-s4-the-route — close root structural-success coverage, including the actual base advance and outer-loop back edge.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootSplit.Structural
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

 theorem root_advance_no_calls : FlowTasks (fun _ => false) ([.stmt advance] ++ rootLocalSentinel) := by
   unfold FlowTasks
   repeat' constructor
   all_goals decide +kernel

 theorem root_advance_covered (pre : RootPre a entry) (c : Config) (s : LexState)
     (source : RootSourceAt entry {c with todo := .stmt advance :: c.todo})
     (current : Current a c s count) (stack : IndentStack a c a.scratch count next)
     (bound : next ≤ a.n) (nextRead : Inputs c [("next@5638",u64 next),("consumed@5293",u64 a.n)]) :
     ∃ t, Hoare.Checked lexerS3 a advance c .normal [] t ∧ Effect LaserFragment.fn_935 c t (fun _ => False) ∧
       Current a t {s with base := next} count ∧ IndentStack a t a.scratch count next ∧
       Inputs t [("consumed@5293",u64 a.n)] ∧ RootCoveredPath a entry {c with todo := .stmt advance :: c.todo} t := by
   let isolated := {c with todo := []}
   obtain ⟨last,checked,effect,after,afterStack,reads⟩ := advance_checked a isolated s count next
     (current_todo current _) stack bound nextRead
   have callers : c.callers = [] := current.2.2.1
   have afterCallers : last.callers = [] := after.2.2.1
   have initialEq : outerSuffix c.todo isolated = c := by
     cases c
     simp_all [isolated,outerSuffix,outerCallers]
   have actualChecked := root_checked_outerSuffix (suffix := c.todo) checked
   rw [initialEq] at actualChecked
   have actualEffect := root_effect_outerSuffix (suffix := c.todo) effect
   rw [initialEq] at actualEffect
   have covered := root_callfree_checked_covered pre source callers root_advance_no_calls checked
     (effect.weaken (fun _ h => False.elim h))
   refine ⟨outerSuffix c.todo last,actualChecked,actualEffect,?_,afterStack,reads,covered⟩
   simpa only [outerSuffix,afterCallers,outerCallers,List.isEmpty_nil,ite_true] using
     current_todo after (last.todo ++ c.todo)

theorem root_structural_resources : RootStructuralResources := by
  intro a entry pre c l s count savedDepth refusal badCol ready zero source
  let helpers := helper_summaries a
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
  have recoveryEq : {d with todo := .stmt recovery :: d.todo} = c := Split.restore_todo todo
  have recoverySource : RootSourceAt entry {d with todo := .stmt recovery :: d.todo} := by
    rw [recoveryEq]
    exact source
  obtain ⟨m,hrec,erec,cm,sm,kept,recCov⟩ := root_recovery_success_covered a helpers d s pre recoverySource count l.pos l.finish
    (current_todo current _) stack (by omega) (by omega) finishRead refusalRead (by simpa using credit)
  have p1 : RootCoveredPath a entry c m := by rwa [recoveryEq] at recCov
  have mTodo : m.todo = .stmt advance :: marker l.header.s.base a.n := normal_todo hrec
  have nextRead : Inputs m [("next@5638",u64 l.next),("consumed@5293",u64 a.n)] := by
    intro nv hm
    simp only [List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    · exact (kept "next@5638" (by simp [keep]) (by decide)).trans (lineInputs ("next@5638",u64 l.next) (by simp))
    · exact (kept "consumed@5293" (by simp [keep]) (by decide)).trans (lineInputs ("consumed@5293",u64 a.n) (by simp))
  let e := {m with todo := marker l.header.s.base a.n}
  have paid := stack_mono_paid sm (show l.pos ≤ l.next by omega) nextBound
  have advanceEq : {e with todo := .stmt advance :: e.todo} = m := Split.restore_todo mTodo
  have advanceSource : RootSourceAt entry {e with todo := .stmt advance :: e.todo} := by
    rw [advanceEq]
    exact source.after p1
  obtain ⟨v,hadv,eadv,cv,sv,consumed,advanceCov⟩ := root_advance_covered pre e (newlined s) advanceSource
    (current_todo cm _) paid nextBound nextRead
  have p2 : RootCoveredPath a entry m v := by rwa [advanceEq] at advanceCov
  have vTodo : v.todo = marker l.header.s.base a.n := normal_todo hadv
  let w := {v with todo := headTasks (some [a.n-l.header.s.base])}
  have nextStep := CoreRules.step_loopNext lexerS3 {v with todo := outerRest}
    (prep := prep) (cond := condition) (ann := annotation) (body := body) (rank := [a.n-l.header.s.base])
  have stepActual : step lexerS3 v = .next w := by
    change step lexerS3 {v with todo := marker l.header.s.base a.n} = .next w at nextStep
    rwa [Split.restore_todo vTodo] at nextStep
  have p3 : RootCoveredPath a entry v w := root_covered_todo_step cv.2.1 stepActual
  refine ⟨w,p1.trans (p2.trans p3),?_⟩
  apply progressed_of_success a c w l s count savedDepth badCol original
  · exact current_todo cv _
  · exact sv
  · exact consumed
  · rfl


#print axioms root_structural_resources
end S4Shape.Callee
