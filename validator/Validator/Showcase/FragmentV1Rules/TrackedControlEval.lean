import Lean.Elab.Tactic
import Validator.Showcase.FragmentV1Rules.TrackedControl

/-!+[inferred] Equation certificates for symbolic execution. These keep each
normalization small: compose checked equations rather than putting an entire
statement tree through one simplifier proof term.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compositional symbolic evaluation.
-/
namespace Validator.Showcase.FragmentV1.Hoare.Symbolic
variable {σ : Type} {env middle : Env × σ}

theorem trackedControl_exec_seq (left : execTrackedControl atom locals readonly lengths env a = .ok (middle,flow))
    (right : (match flow with
      | .normal => execTrackedControl atom locals readonly lengths middle b
      | _ => pure (middle,flow)) = .ok result) :
    execTrackedControl atom locals readonly lengths env (.seq a b) = .ok result := by
  simp only [execTrackedControl,left,Bind.bind,Except.bind]
  cases flow <;> exact right

theorem trackedControl_exec_ite (cond : Expr)
    (prep : execTrackedControl atom locals readonly lengths env setup = .ok (middle,.normal))
    (test : eval middle.1 lengths cond = .ok (.bool flag))
    (branch : execTrackedControl atom locals readonly lengths middle (if flag then yes else no) = .ok result) :
    execTrackedControl atom locals readonly lengths env (.ite setup cond yes no) = .ok result := by
  simp only [execTrackedControl,prep,Bind.bind,Except.bind,test,Value.asBool,Pure.pure,Except.pure]
  cases flag <;> exact branch

theorem trackedControl_exec_assign (value : eval env.1 lengths e = .ok v)
    (declared : locals.find? (·.name == dst) = some decl) (unprotected : dst ∉ readonly)
    (typed : decl.ty.accepts v = true) :
    execTrackedControl atom locals readonly lengths env (.assign dst e) = .ok ((((dst,v)::env.1,env.2)),.normal) := by
  simp only [execTrackedControl,value,Bind.bind,Except.bind,declared,Option.toExcept,unprotected,
    ↓reduceIte,typed]
  rfl

theorem trackedControl_exec_guard (test : eval env.1 lengths e = .ok (.bool true)) :
    execTrackedControl atom locals readonly lengths env (.guard e site code) = .ok (env,.normal) := by
  simp only [execTrackedControl,test,Bind.bind,Except.bind,Value.asBool]; rfl

theorem trackedControl_exec_fact (test : eval env.1 lengths fact.proposition = .ok (.bool true)) :
    execTrackedControl atom locals readonly lengths env (.fact fact) = .ok (env,.normal) := by
  simp only [execTrackedControl,test,Bind.bind,Except.bind,Value.asBool]; rfl

theorem trackedControl_exec_return (values : evalList env.1 lengths es = .ok vs) :
    execTrackedControl atom locals readonly lengths env (.ret es) = .ok (env,.returned vs) := by
  simp only [execTrackedControl,values,Bind.bind,Except.bind]; rfl

theorem trackedControl_exec_load (read : atom env (.load dst buf idx field check) = .ok result) :
    execTrackedControl atom locals readonly lengths env (.load dst buf idx field check) = .ok result := read

theorem trackedControl_exec_call (checked : atom env (.call dst name args site) = .ok result) :
    execTrackedControl atom locals readonly lengths env (.call dst name args site) = .ok result := checked

theorem trackedControl_exec_store (checked : atom env (.store buf idx field value check) = .ok result) :
    execTrackedControl atom locals readonly lengths env (.store buf idx field value check) = .ok result := checked

theorem trackedControl_exec_checkAccess (checked : atom env (.checkAccess buf idx fields write check) = .ok result) :
    execTrackedControl atom locals readonly lengths env (.checkAccess buf idx fields write check) = .ok result := checked

theorem trackedControl_exec_while (cond : Expr) (checked : atom env (.while prep cond ann body) = .ok result) :
    execTrackedControl atom locals readonly lengths env (.while prep cond ann body) = .ok result := checked

open Lean Meta Elab Tactic

private def applyTrackedControlRule (name : Lean.Name) : TacticM Unit := do
  let goals ← (← getMainGoal).applyConst name { newGoals := .nonDependentOnly }
  replaceMainGoal goals

/-- Select only the rule for the visible statement constructor. Unrestricted
`apply trackedControl_exec_seq` can unfold unrelated monadic goals and invent more statements;
this tactic deliberately refuses every goal without an `execTrackedControl` head. -/
elab "tracked_control_step" : tactic => withMainContext do
  let target ← instantiateMVars (← getMainTarget)
  unless target.isAppOfArity ``Eq 3 do throwError "expected execution equation"
  let lhs ← withTransparency .reducible <| whnf (target.getArg! 1)
  if lhs.isAppOf ``Except.ok then
    evalTactic (← `(tactic| rfl))
    return
  unless lhs.isAppOfArity ``execTrackedControl 7 do throwError "expected execTrackedControl head"
  let stmt ← whnf (lhs.getArg! 6)
  match stmt.getAppFn.constName? with
  | some ``Stmt.seq => applyTrackedControlRule ``trackedControl_exec_seq
  | some ``Stmt.ite => applyTrackedControlRule ``trackedControl_exec_ite
  | some ``Stmt.assign => applyTrackedControlRule ``trackedControl_exec_assign
  | some ``Stmt.guard => applyTrackedControlRule ``trackedControl_exec_guard
  | some ``Stmt.fact => applyTrackedControlRule ``trackedControl_exec_fact
  | some ``Stmt.ret => applyTrackedControlRule ``trackedControl_exec_return
  | some ``Stmt.skip | some ``Stmt.breakLoop | some ``Stmt.continueLoop =>
    evalTactic (← `(tactic| rfl))
  | some ``Stmt.load => applyTrackedControlRule ``trackedControl_exec_load
  | some ``Stmt.call => applyTrackedControlRule ``trackedControl_exec_call
  | some ``Stmt.store => applyTrackedControlRule ``trackedControl_exec_store
  | some ``Stmt.checkAccess => applyTrackedControlRule ``trackedControl_exec_checkAccess
  | some ``Stmt.while => applyTrackedControlRule ``trackedControl_exec_while
  | _ => throwError "constructor has no symbolic stepping rule"

end Validator.Showcase.FragmentV1.Hoare.Symbolic
