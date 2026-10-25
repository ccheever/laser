import Validator.Showcase.FragmentV1Rules.ControlEval

/-!
[inferred] Small equation certificates for summarized call callbacks.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — explicit call nodes in checked evaluation.
-/
namespace Validator.Showcase.FragmentV1.Hoare.Symbolic

theorem exec_call (checked : atom env (.call dst name args site) = .ok result) :
    execControl atom locals readonly lengths env (.call dst name args site) = .ok result := checked

open Lean Meta Elab Tactic
elab "control_call_step" : tactic => withMainContext do
  let target ← instantiateMVars (← getMainTarget)
  unless target.isAppOfArity ``Eq 3 do throwError "expected execution equation"
  let lhs ← withTransparency .reducible <| whnf (target.getArg! 1)
  unless lhs.isAppOfArity ``execControl 6 do throwError "expected execControl head"
  let stmt ← whnf (lhs.getArg! 5)
  unless stmt.isAppOf ``Stmt.call do throwError "expected call"
  let goals ← (← getMainGoal).applyConst ``exec_call { newGoals := .nonDependentOnly }
  replaceMainGoal goals

end Validator.Showcase.FragmentV1.Hoare.Symbolic
