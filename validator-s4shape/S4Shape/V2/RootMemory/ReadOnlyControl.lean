import S4Shape.V2.RootMemory.CellProtection

-- @ref LLP 0002.003#118-s4-the-route — preserve the literal root's protected formal names through actual control transitions.
namespace S4Shape.V2.RootMemory.ReadOnlyControl
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

def argSafe (name : Name) : CallArg → Bool
  | .inout names => !names.contains name
  | _ => true

/-- A narrow syntactic effect check on literal statements, independent of all
cleanup passes. Values may be read and passed by value, but never borrowed. -/
def stmtSafe (name : Name) : Stmt → Bool
  | .assign dst _ | .load dst _ _ _ _ | .loadLane dst _ _ _ => dst != name
  | .call dst _ args _ => !dst.contains name && args.all (argSafe name)
  | .seq a b => stmtSafe name a && stmtSafe name b
  | .ite prep _ yes no => stmtSafe name prep && stmtSafe name yes && stmtSafe name no
  | .while prep _ _ body => stmtSafe name prep && stmtSafe name body
  | _ => true

def TaskSafe (name : Name) : Task → Prop
  | .stmt stmt => stmtSafe name stmt = true
  | .branch _ yes no => stmtSafe name yes = true ∧ stmtSafe name no = true
  | .loopHead prep _ _ body _ | .loopTest prep _ _ body _ | .loopNext prep _ _ body _ =>
    stmtSafe name prep = true ∧ stmtSafe name body = true
  | .loopBreak _ => True

def TodoSafe (name : Name) (tasks : List Task) : Prop := ∀ task ∈ tasks, TaskSafe name task

theorem todo_cons : TodoSafe name (task :: rest) ↔ TaskSafe name task ∧ TodoSafe name rest := by
  simp [TodoSafe]

theorem loop_exit (safe : TodoSafe name tasks) (exited : loopExit mode tasks = .ok after) : TodoSafe name after := by
  induction tasks with
  | nil => simp [loopExit] at exited
  | cons task rest ih =>
    have head := (todo_cons.mp safe).1
    have tail := (todo_cons.mp safe).2
    cases task with
    | loopNext prep cond ann body rank =>
      cases mode <;> cases exited <;> simp_all [loopExit,todo_cons,TaskSafe]
    | _ =>
      all_goals exact ih tail exited

theorem ordinary_todo (safe : TodoSafe name c.todo) (noTransfer : ¬ FrameTransfer c)
    (next : step p c = .next t) : TodoSafe name t.todo := by
  have ok : perform p c = .ok (.next t) := by
    unfold step at next
    cases h : perform p c <;> simp_all
  cases c with
  | mk state frame todo callers =>
    cases todo with
    | nil => exact False.elim (noTransfer trivial)
    | cons task rest =>
      obtain ⟨head,tail⟩ := todo_cons.mp safe
      cases task with
      | stmt statement =>
        cases statement with
        | call dst callee args site => exact False.elim (noTransfer trivial)
        | ret expressions => exact False.elim (noTransfer trivial)
        | breakLoop | continueLoop =>
          all_goals simp only [perform,performStmt] at ok
          all_goals obtain ⟨tasks,exited,ok⟩ := (Statements.bind_ok _ _ _).mp ok
          all_goals cases ok
          all_goals exact loop_exit tail exited
        | _ =>
          all_goals simp only [perform,performStmt,bind,Except.bind,pure,Except.pure] at ok
          all_goals repeat' (first | split at ok | simp only [bind,Except.bind,pure,Except.pure,
            Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at ok)
          all_goals try contradiction
          all_goals cases ok <;> simp_all [TodoSafe,TaskSafe,stmtSafe,Bool.and_eq_true]
      | _ =>
        all_goals simp only [perform,bind,Except.bind,pure,Except.pure] at ok
        all_goals repeat' (first | split at ok | simp only [bind,Except.bind,pure,Except.pure,
          Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at ok)
        all_goals try contradiction
        all_goals cases ok <;> simp_all [TodoSafe,TaskSafe,stmtSafe,Bool.and_eq_true]

#print axioms ordinary_todo
end S4Shape.V2.RootMemory.ReadOnlyControl
