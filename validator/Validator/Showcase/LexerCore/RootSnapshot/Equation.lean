import Validator.Showcase.FragmentV1Rules.TrackedEval

/-! [inferred] Apply C1 equation rules after stripping Lean goal metadata.
The extra load rule only exposes the already checked atomic extension.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — small compositional kernel certificates.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Hoare.Symbolic

theorem tracked_load (run : atom env (.load dst buf idx field check) = .ok result) :
    execTracked atom locals readonly lengths env (.load dst buf idx field check) = .ok result := run

open Lean Meta Elab Tactic
elab "record_step" : tactic => withMainContext do
  let target := (← instantiateMVars (← getMainTarget)).consumeMData
  unless target.isAppOfArity ``Eq 3 do throwError "expected execution equation"
  let lhs := (← withTransparency .reducible <| whnf (target.getArg! 1)).consumeMData
  if lhs.isAppOf ``Except.ok then
    evalTactic (← `(tactic| rfl))
    return
  unless lhs.isAppOfArity ``execTracked 7 do throwError "expected tracked execution"
  let stmt := (← whnf (lhs.getArg! 6)).consumeMData
  let rule ← match stmt.getAppFn.constName? with
    | some ``Stmt.seq => pure ``tracked_seq
    | some ``Stmt.ite => pure ``tracked_ite
    | some ``Stmt.assign => pure ``tracked_assign
    | some ``Stmt.guard => pure ``tracked_guard
    | some ``Stmt.fact => pure ``tracked_fact
    | some ``Stmt.ret => pure ``tracked_return
    | some ``Stmt.store => pure ``tracked_store
    | some ``Stmt.checkAccess => pure ``tracked_checkAccess
    | some ``Stmt.load => pure ``tracked_load
    | _ => throwError "no record equation rule for constructor"
  let goals ← (← getMainGoal).applyConst rule {newGoals := .nonDependentOnly}
  replaceMainGoal goals

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
