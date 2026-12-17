private theorem sameDispatch (a b : Block)
    (layout : a.program.layout = b.program.layout)
    (eq : agree (portable a.program) (portable b.program)) : k a = k b := by
  funext args
  unfold k applyBlock
  rw [layout]
  cases ha : portable a.program <;> cases hb : portable b.program <;>
    simp only [ha, hb, agree] at eq <;> try contradiction
  cases marshal b.program.layout args with
  | none => rfl
  | some ws => exact congrArg some (eq fun i => ws[i]?.getD 0)

open Lean Elab Tactic in
elab "decode_pair" : tactic => liftMetaTactic1 fun g => do
  let goal ← g.getType
  unless goal.isAppOf ``agree do throwError "expected packet agreement"
  let a ← Meta.reduce goal.appFn!.appArg!
  let b ← Meta.reduce goal.appArg!
  unless a.isAppOf ``Option.some && b.isAppOf ``Option.some do
    throwError "invalid portable packet"
  g.replaceTargetDefEq (mkApp2 (mkConst ``agree) a b)
