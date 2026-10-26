import S4Shape.V2.Prep.ScopeInvariant
import S4Shape.V2.Prep.Syntax

-- @ref LLP 0002.003#118-s4-the-route — preserve certified atomic heads in the original activation, including pending returns.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

def stmtHeads (allowed : Stmt → Bool) : Stmt → Bool
  | .seq a b => stmtHeads allowed a && stmtHeads allowed b
  | .ite prep _ yes no => stmtHeads allowed prep && stmtHeads allowed yes && stmtHeads allowed no
  | .while prep _ _ body => stmtHeads allowed prep && stmtHeads allowed body
  | .breakLoop | .continueLoop => false
  | s => allowed s

def taskHeads (allowed : Stmt → Bool) : Task → Bool
  | .stmt stmt => stmtHeads allowed stmt
  | .branch _ yes no => stmtHeads allowed yes && stmtHeads allowed no
  | .loopHead prep _ _ body _ | .loopTest prep _ _ body _ | .loopNext prep _ _ body _ =>
    stmtHeads allowed prep && stmtHeads allowed body
  | .loopBreak _ => true

def HeadTasks (allowed : Stmt → Bool) (tasks : List Task) : Prop :=
  tasks.any prepTaskReturns = true ∧ tasks.all (taskHeads allowed) = true

theorem headTasks_nonempty (valid : HeadTasks allowed tasks) : tasks ≠ [] := by
  intro empty
  simp only [HeadTasks,empty,List.any_nil,Bool.false_eq_true,false_and] at valid

theorem headTasks_call_tail (valid : HeadTasks allowed (.stmt (.call dst name args site) :: tail)) :
    HeadTasks allowed tail := by
  have returns : tail.any prepTaskReturns = true := by
    simpa only [List.any_cons,prepTaskReturns,stmtReturns,Bool.false_or] using valid.1
  have heads : taskHeads allowed (.stmt (.call dst name args site)) = true ∧
      tail.all (taskHeads allowed) = true := by
    simpa only [List.all_cons,Bool.and_eq_true] using valid.2
  exact ⟨returns,heads.2⟩

theorem headTasks_perform
    (discipline : HeadTasks allowed active) (todo : c.todo = active ++ suffix)
    (ordinary : ¬ FrameTransfer c) (next : step p c = .next t) :
    ∃ after_, t.todo = after_ ++ suffix ∧ HeadTasks allowed after_ := by
  have actual := perform_of_next next
  cases active with
  | nil => exact False.elim (headTasks_nonempty discipline rfl)
  | cons task rest =>
    have good : taskHeads allowed task = true ∧ rest.all (taskHeads allowed) = true := by
      simpa only [HeadTasks,List.all_cons,Bool.and_eq_true] using discipline.2
    have returns : prepTaskReturns task = true ∨ rest.any prepTaskReturns = true := by
      simpa only [List.any_cons,Bool.or_eq_true_iff] using discipline.1
    cases task with
    | stmt stmt =>
      cases stmt <;> simp only [taskHeads,stmtHeads,Bool.and_eq_true] at good
      all_goals try {exact False.elim (Bool.noConfusion good.1)}
      all_goals simp only [FrameTransfer,todo,List.cons_append] at ordinary
      all_goals try {exact False.elim (ordinary trivial)}
      all_goals simp only [perform,performStmt,todo,List.cons_append,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual
      all_goals repeat' first
        | split at actual
        | simp only [Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.not_false,
            Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at actual
      all_goals try contradiction
      all_goals cases actual
      all_goals first
        | solve | refine ⟨rest,rfl,?_,?_⟩ <;> simp_all [HeadTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskHeads,stmtHeads,Bool.or_eq_true_iff,Bool.and_eq_true] <;> grind
        | solve | refine ⟨_ :: rest,rfl,?_,?_⟩ <;> simp_all [HeadTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskHeads,stmtHeads,Bool.or_eq_true_iff,Bool.and_eq_true] <;> grind
        | solve | refine ⟨_ :: _ :: rest,rfl,?_,?_⟩ <;> simp_all [HeadTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskHeads,stmtHeads,Bool.or_eq_true_iff,Bool.and_eq_true]
    | branch condition yes no | loopHead prep condition ann body previous
    | loopTest prep condition ann body previous | loopNext prep condition ann body rank | loopBreak ann =>
      all_goals simp only [perform,todo,List.cons_append,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual
      all_goals repeat' first
        | split at actual
        | simp only [Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.not_false,
            Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at actual
      all_goals try contradiction
      all_goals cases actual
      all_goals first
        | solve | refine ⟨rest,rfl,?_,?_⟩ <;> simp_all [HeadTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskHeads,stmtHeads,Bool.or_eq_true_iff,Bool.and_eq_true] <;> grind
        | solve | refine ⟨_ :: rest,rfl,?_,?_⟩ <;> simp_all [HeadTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskHeads,stmtHeads,Bool.or_eq_true_iff,Bool.and_eq_true] <;> grind
        | solve | refine ⟨_ :: _ :: rest,rfl,?_,?_⟩ <;> simp_all [HeadTasks,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskHeads,stmtHeads,Bool.or_eq_true_iff,Bool.and_eq_true] <;> grind

theorem headSyntax_steps
    (old : OldActivation p frame limit) (bound : limit ≤ c.state.nextCell)
    (discipline : ScopeInvariant frame suffix (HeadTasks allowed) c) (path : Steps p n c d) :
    ScopeInvariant frame suffix (HeadTasks allowed) d :=
  ScopeInvariant.steps old bound discipline (fun _ => headTasks_nonempty)
    (fun _ _ _ _ _ => headTasks_call_tail)
    (fun _ _ _ h todo transfer next => headTasks_perform h todo transfer next) path

end S4Shape.Callee
