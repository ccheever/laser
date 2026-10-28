import Lean.Elab.Tactic
import S6.ScanLine.ReadAtIR

/-!
[inferred] Small execution equations keep finite prefix certificates compact.
The tactic only selects the equation for the visible frozen IR constructor.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic finite-control certificates.
-/
namespace S6.ScanLine
open Validator.Showcase.FragmentV1 Hoare.CoreRules.Symbolic
variable {fact : Fact}

theorem scan_exec_seq (first : execControl atom locals keep lengths env left = .ok (middle,flow))
    (last : (match flow with
      | .normal => execControl atom locals keep lengths middle right
      | _ => pure (middle,flow)) = .ok result) :
    execControl atom locals keep lengths env (.seq left right) = .ok result := by
  simp only [execControl,first,Bind.bind,Except.bind]
  cases flow <;> exact last

theorem scan_exec_ite (test : Validator.Showcase.FragmentV1.Expr)
    (prep : execControl atom locals keep lengths env setup = .ok (middle,.normal))
    (value : Hoare.CoreRules.Symbolic.eval middle lengths test = .ok (.bool flag))
    (branch : execControl atom locals keep lengths middle (if flag then yes else no) = .ok result) :
    execControl atom locals keep lengths env (.ite setup test yes no) = .ok result := by
  simp only [execControl,prep,Bind.bind,Except.bind,value,Value.asBool,Pure.pure,Except.pure]
  cases flag <;> exact branch

theorem scan_exec_assign (value : Hoare.CoreRules.Symbolic.eval env lengths e = .ok v)
    (decl : locals.find? (·.name == dst) = some declaration) (free : dst ∉ keep)
    (typed : declaration.ty.accepts v = true) :
    execControl atom locals keep lengths env (.assign dst e) = .ok ((dst,v)::env,.normal) := by
  simp only [execControl,value,Bind.bind,Except.bind,decl,Option.toExcept,free,typed,↓reduceIte]
  rfl

theorem scan_exec_guard (test : Hoare.CoreRules.Symbolic.eval env lengths e = .ok (.bool true)) :
    execControl atom locals keep lengths env (.guard e site code) = .ok (env,.normal) := by
  simp only [execControl,test,Bind.bind,Except.bind,Value.asBool]
  rfl

theorem scan_exec_fact (test : Hoare.CoreRules.Symbolic.eval env lengths fact.proposition = .ok (.bool true)) :
    execControl atom locals keep lengths env (.fact fact) = .ok (env,.normal) := by
  simp only [execControl,test,Bind.bind,Except.bind,Value.asBool]
  rfl

theorem scan_exec_load (read : atom env (.load dst buffer index field check) = .ok result) :
    execControl atom locals keep lengths env (.load dst buffer index field check) = .ok result := read

theorem scan_exec_call (read : atom env (.call dst name args site) = .ok result) :
    execControl atom locals keep lengths env (.call dst name args site) = .ok result := read

open Lean Meta Elab Tactic
elab "scan_control_step" : tactic => withMainContext do
  let target ← instantiateMVars (← getMainTarget)
  unless target.isAppOfArity ``Eq 3 do throwError "expected execution equation"
  let lhs ← withTransparency .reducible <| whnf (target.getArg! 1)
  if lhs.isAppOf ``Except.ok then
    evalTactic (← `(tactic| rfl))
    return
  unless lhs.isAppOfArity ``Hoare.CoreRules.Symbolic.execControl 6 do throwError "expected execControl"
  let stmt ← whnf (lhs.getArg! 5)
  let rule ← match stmt.getAppFn.constName? with
    | some ``Stmt.seq => pure ``scan_exec_seq
    | some ``Stmt.ite => pure ``scan_exec_ite
    | some ``Stmt.assign => pure ``scan_exec_assign
    | some ``Stmt.guard => pure ``scan_exec_guard
    | some ``Stmt.fact => pure ``scan_exec_fact
    | some ``Stmt.load => pure ``scan_exec_load
    | some ``Stmt.call => pure ``scan_exec_call
    | some ``Stmt.skip | some ``Stmt.breakLoop | some ``Stmt.continueLoop =>
      evalTactic (← `(tactic| rfl))
      return
    | _ => throwError "no finite control equation"
  let goals ← (← getMainGoal).applyConst rule {newGoals := .nonDependentOnly}
  replaceMainGoal goals
end S6.ScanLine
