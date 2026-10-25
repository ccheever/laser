import Lean.Elab.Tactic
import Validator.Showcase.FragmentV1Rules.Tracked

/-!+[inferred] Equation certificates for symbolic execution. These keep each
normalization small: compose checked equations rather than putting an entire
statement tree through one simplifier proof term.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compositional symbolic evaluation.
-/
namespace Validator.Showcase.FragmentV1.Hoare.Symbolic
variable {σ : Type} {env middle : Env × σ}

theorem tracked_seq (left : execTracked atom locals readonly lengths env a = .ok (middle,flow))
    (right : (match flow with
      | none => execTracked atom locals readonly lengths middle b
      | some vs => pure (middle,some vs)) = .ok result) :
    execTracked atom locals readonly lengths env (.seq a b) = .ok result := by
  simp only [execTracked,left,Bind.bind,Except.bind]
  cases flow <;> exact right

theorem tracked_ite (cond : Expr)
    (prep : execTracked atom locals readonly lengths env setup = .ok (middle,none))
    (test : eval middle.1 lengths cond = .ok (.bool flag))
    (branch : execTracked atom locals readonly lengths middle (if flag then yes else no) = .ok result) :
    execTracked atom locals readonly lengths env (.ite setup cond yes no) = .ok result := by
  simp only [execTracked,prep,Bind.bind,Except.bind,test,Value.asBool,Pure.pure,Except.pure]
  cases flag <;> exact branch

theorem tracked_assign (value : eval env.1 lengths e = .ok v)
    (declared : locals.find? (·.name == dst) = some decl) (unprotected : dst ∉ readonly)
    (typed : decl.ty.accepts v = true) :
    execTracked atom locals readonly lengths env (.assign dst e) = .ok (((dst,v)::env.1,env.2),none) := by
  simp only [execTracked,value,Bind.bind,Except.bind,declared,Option.toExcept,unprotected,
    ↓reduceIte,typed]
  rfl

theorem tracked_guard (test : eval env.1 lengths e = .ok (.bool true)) :
    execTracked atom locals readonly lengths env (.guard e site code) = .ok (env,none) := by
  simp only [execTracked,test,Bind.bind,Except.bind,Value.asBool]; rfl

theorem tracked_fact (test : eval env.1 lengths fact.proposition = .ok (.bool true)) :
    execTracked atom locals readonly lengths env (.fact fact) = .ok (env,none) := by
  simp only [execTracked,test,Bind.bind,Except.bind,Value.asBool]; rfl

theorem tracked_return (values : evalList env.1 lengths es = .ok vs) :
    execTracked atom locals readonly lengths env (.ret es) = .ok (env,some vs) := by
  simp only [execTracked,values,Bind.bind,Except.bind]; rfl

theorem tracked_store (read : atom env (.store buf idx field expr check) = .ok result) :
    execTracked atom locals readonly lengths env (.store buf idx field expr check) = .ok result := read

theorem tracked_checkAccess (run : atom env (.checkAccess buf idx fields write check) = .ok result) :
    execTracked atom locals readonly lengths env (.checkAccess buf idx fields write check) = .ok result := run

open Lean Meta Elab Tactic

private def applyTrackedRule (name : Lean.Name) : TacticM Unit := do
  let goals ← (← getMainGoal).applyConst name { newGoals := .nonDependentOnly }
  replaceMainGoal goals

/-- Select only the rule for the visible statement constructor. Unrestricted
`apply tracked_seq` can unfold unrelated monadic goals and invent more statements;
this tactic deliberately refuses every goal without an `execTracked` head. -/
elab "tracked_step" : tactic => withMainContext do
  let target ← instantiateMVars (← getMainTarget)
  unless target.isAppOfArity ``Eq 3 do throwError "expected execution equation"
  let lhs ← withTransparency .reducible <| whnf (target.getArg! 1)
  if lhs.isAppOf ``Except.ok then
    evalTactic (← `(tactic| rfl))
    return
  unless lhs.isAppOfArity ``execTracked 7 do throwError "expected execTracked head"
  let stmt ← whnf (lhs.getArg! 6)
  match stmt.getAppFn.constName? with
  | some ``Stmt.seq => applyTrackedRule ``tracked_seq
  | some ``Stmt.ite => applyTrackedRule ``tracked_ite
  | some ``Stmt.assign => applyTrackedRule ``tracked_assign
  | some ``Stmt.guard => applyTrackedRule ``tracked_guard
  | some ``Stmt.fact => applyTrackedRule ``tracked_fact
  | some ``Stmt.ret => applyTrackedRule ``tracked_return
  | some ``Stmt.skip =>
    evalTactic (← `(tactic| rfl))
  | some ``Stmt.store => applyTrackedRule ``tracked_store
  | some ``Stmt.checkAccess => applyTrackedRule ``tracked_checkAccess
  | _ => throwError "constructor has no symbolic stepping rule"

end Validator.Showcase.FragmentV1.Hoare.Symbolic
