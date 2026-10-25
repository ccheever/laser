import Lean.Elab.Tactic
import Validator.Showcase.LexerCore.Rules.Control

/-!+[inferred] Equation certificates for symbolic execution. These keep each
normalization small: compose checked equations rather than putting an entire
statement tree through one simplifier proof term.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compositional symbolic evaluation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootPhysical.Eval
open Hoare.CoreRules Hoare.CoreRules.Symbolic
variable {env middle : Env} {flow : Flow}

theorem exec_seq (left : execControl atom locals readonly lengths env a = .ok (middle,flow))
    (right : (match flow with
      | .normal => execControl atom locals readonly lengths middle b
      | _ => pure (middle,flow)) = .ok result) :
    execControl atom locals readonly lengths env (.seq a b) = .ok result := by
  simp only [execControl,left,Bind.bind,Except.bind]
  cases flow <;> exact right

theorem exec_ite (cond : Expr)
    (prep : execControl atom locals readonly lengths env setup = .ok (middle,.normal))
    (test : Symbolic.eval middle lengths cond = .ok (.bool flag))
    (branch : execControl atom locals readonly lengths middle (if flag then yes else no) = .ok result) :
    execControl atom locals readonly lengths env (.ite setup cond yes no) = .ok result := by
  simp only [execControl,prep,Bind.bind,Except.bind,test,Value.asBool,Pure.pure,Except.pure]
  cases flag <;> exact branch

theorem exec_assign (value : Symbolic.eval env lengths e = .ok v)
    (declared : locals.find? (·.name == dst) = some decl) (unprotected : dst ∉ readonly)
    (typed : decl.ty.accepts v = true) :
    execControl atom locals readonly lengths env (.assign dst e) = .ok (((dst,v)::env),.normal) := by
  simp only [execControl,value,Bind.bind,Except.bind,declared,Option.toExcept,unprotected,
    ↓reduceIte,typed]
  rfl

theorem exec_guard (test : Symbolic.eval env lengths e = .ok (.bool true)) :
    execControl atom locals readonly lengths env (.guard e site code) = .ok (env,.normal) := by
  simp only [execControl,test,Bind.bind,Except.bind,Value.asBool]; rfl

theorem exec_fact (test : Symbolic.eval env lengths fact.proposition = .ok (.bool true)) :
    execControl atom locals readonly lengths env (.fact fact) = .ok (env,.normal) := by
  simp only [execControl,test,Bind.bind,Except.bind,Value.asBool]; rfl

theorem exec_return (values : Symbolic.evalList env lengths es = .ok vs) :
    execControl atom locals readonly lengths env (.ret es) = .ok (env,.returned vs) := by
  simp only [execControl,values,Bind.bind,Except.bind]; rfl

theorem exec_load (read : atom env (.load dst buf idx field check) = .ok result) :
    execControl atom locals readonly lengths env (.load dst buf idx field check) = .ok result := read

theorem exec_call (call : atom env (.call dst name args site) = .ok result) :
    execControl atom locals readonly lengths env (.call dst name args site) = .ok result := call

open Lean Meta Elab Tactic

private def applyControlRule (name : Lean.Name) : TacticM Unit := do
  let goals ← (← getMainGoal).applyConst name { newGoals := .nonDependentOnly }
  replaceMainGoal goals

/-- Select only the rule for the visible statement constructor. Unrestricted
`apply exec_seq` can unfold unrelated monadic goals and invent more statements;
this tactic deliberately refuses every goal without an `execControl` head. -/
elab "root_control_step" : tactic => withMainContext do
  let target ← instantiateMVars (← getMainTarget)
  unless target.isAppOfArity ``Eq 3 do throwError "expected execution equation"
  let lhs ← withTransparency .reducible <| whnf (target.getArg! 1)
  if lhs.isAppOf ``Except.ok then
    evalTactic (← `(tactic| rfl))
    return
  unless lhs.isAppOfArity ``execControl 6 do throwError "expected execControl head"
  let stmt ← whnf (lhs.getArg! 5)
  match stmt.getAppFn.constName? with
  | some ``Stmt.seq => applyControlRule ``exec_seq
  | some ``Stmt.ite => applyControlRule ``exec_ite
  | some ``Stmt.assign => applyControlRule ``exec_assign
  | some ``Stmt.guard => applyControlRule ``exec_guard
  | some ``Stmt.fact => applyControlRule ``exec_fact
  | some ``Stmt.ret => applyControlRule ``exec_return
  | some ``Stmt.skip | some ``Stmt.breakLoop | some ``Stmt.continueLoop =>
    evalTactic (← `(tactic| rfl))
  | some ``Stmt.load => applyControlRule ``exec_load
  | some ``Stmt.call => applyControlRule ``exec_call
  | _ => throwError "constructor has no symbolic stepping rule"

end Validator.Showcase.FragmentV1.Lexer.RootPhysical.Eval
