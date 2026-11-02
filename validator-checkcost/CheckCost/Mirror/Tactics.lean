import CheckCost.Mirror.Transport
import Lean

namespace CheckCost.Mirror
open Lean Meta Elab Tactic

private partial def unresolvedField (e : Expr) : MetaM (Option Expr) := do
  let e := (← instantiateMVars e).consumeMData
  if let .const n _ := e.getAppFn then
    if let some (.ctorInfo info) := (← getEnv).find? n then
      for arg in e.getAppArgs[info.numParams...*] do
        if let some field ← unresolvedField arg then return some field
      return none
  if e.isLit then return none
  return some e

-- [observed] Only split the outer recipe match; do not unfold Related or split
-- a match buried in an instruction operand. All results are ordinary proof terms.
elab "mirror_cases" : tactic => liftMetaTactic fun goal => goal.withContext do
  let target := (← instantiateMVars (← goal.getType)).consumeMData
  unless target.isAppOf ``Related do throwError "expected Related"
  let c := target.getAppArgs[1]!
  let some app ← matchMatcherApp? c | throwError "expected outer recipe match"
  let env ← getEnv
  let mut pending : Option Expr := none
  for discr in app.discrs do
    let isCtor := match discr.getAppFn with
      | .const n _ => match env.find? n with
        | some (.ctorInfo _) => true
        | _ => false
      | _ => false
    if !isCtor && !discr.isLit then
      pending := some discr
      break
  let some discr ← (match pending with
    | some discr => pure (some discr)
    | none => unresolvedField app.discrs[0]!)
    | throwError "constructor match should reduce"
  let (vars, goal) ← goal.generalize #[{expr := discr, xName? := some `recipeCase}]
  let branches ← goal.cases vars[0]!
  return branches.toList.map (·.mvarId)

elab "mirror_intro" : tactic => liftMetaTactic fun goal => do
  unless (← instantiateMVars (← goal.getType)).consumeMData.isForall do throwError "expected a binder"
  let (_, goal) ← goal.intro1
  return [goal]

elab "mirror_head " name:str : tactic => withMainContext do
  let target := (← instantiateMVars (← (← getMainGoal).getType)).consumeMData
  unless target.isAppOf ``Related do throwError "expected Related"
  unless target.getAppArgs[1]!.getAppFn.isConstOf name.getString.toName do
    throwError "different recipe head"

elab "mirror_reduce" : tactic => do
  let before ← (← getMainGoal).getType
  evalTactic (← `(tactic| dsimp only))
  if (← getGoals).isEmpty then return
  let after ← (← getMainGoal).getType
  if before == after then throwError "no reduction"

elab "mirror_using " lemma:term : tactic => withMainContext do
  let target := (← instantiateMVars (← (← getMainGoal).getType)).consumeMData
  unless target.isAppOf ``Related do throwError "expected Related"
  let args := target.getAppArgs[2]!.getAppArgs
  let proof ← mkAppM' (← Term.elabTerm lemma none) args
  unless ← isDefEq (← inferType proof) target do throwError "correspondence type differs"
  closeMainGoal `mirror_using proof

end CheckCost.Mirror
