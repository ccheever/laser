import Validator.Showcase.FragmentV1Rules.ControlEval

/-!+[inferred] An atomic loop extension for clients with a separately proved loop
summary. As with memory callbacks, a symbolic result is never trusted alone.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — reusable loop-summary composition.
-/
namespace Validator.Showcase.FragmentV1.Hoare.Symbolic
variable {cond : Expr}

theorem exec_while_atom (run : atom env (.while prep cond ann body) = .ok result) :
    execControl atom locals readonly lengths env (.while prep cond ann body) = .ok result := run

open Lean Meta Elab Tactic

/-- This extension selects only an explicit loop constructor. -/
elab "control_loop_step" : tactic => withMainContext do
  let target ← instantiateMVars (← getMainTarget)
  unless target.isAppOfArity ``Eq 3 do throwError "expected execution equation"
  let lhs ← withTransparency .reducible <| whnf (target.getArg! 1)
  unless lhs.isAppOfArity ``execControl 6 do throwError "expected execControl head"
  let stmt ← whnf (lhs.getArg! 5)
  unless stmt.isAppOfArity ``Stmt.while 4 do throwError "expected while constructor"
  let goals ← (← getMainGoal).applyConst ``exec_while_atom { newGoals := .nonDependentOnly }
  replaceMainGoal goals

end Validator.Showcase.FragmentV1.Hoare.Symbolic
