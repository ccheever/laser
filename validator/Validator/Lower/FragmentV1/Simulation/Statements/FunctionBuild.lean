import Validator.Lower.FragmentV1.Simulation.Statements.StatementBuild

/-!
[inferred] Function wrappers append syntax without modifying earlier output.
The facts concern builder composition only; ingress, calls and egress execution
remain separate simulation obligations.
-- @ref LLP 0002.003#34-producers — preserve statement substreams inside certified function wrappers.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
attribute [local irreducible] expression statement

theorem tail_ingress (ctx : Context) : Tail (ingress ctx) := by
  unfold ingress
  repeat' (first
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_slot _ _ _ _
    | exact tail_memoryAt _ _ _ _ _
    | exact tail_constant _ _
    | exact tail_emit _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | (refine tail_forIn _ _ _ (fun value acc => ?_))
    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']))

theorem tail_parameterRegister (frame : FunctionFrame) (param : Param) : Tail
    (match param with
    | .value name => do
      let h ← liftM (home frame name)
      if let some reg := h.register then
        memoryAt true (← sizeOf h.ty) (homeRegister reg) 6 (frame.offset+h.offset)
      pure (ForInStep.yield PUnit.unit)
    | _ => pure (ForInStep.yield PUnit.unit)) := by
  cases param
  all_goals (repeat' (first
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_memoryAt _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | split))

theorem tail_lowerFunction (p : Program) (allocation : AllocationCandidate) (fn : Function) :
    Tail (lowerFunction p allocation fn) := by
  unfold lowerFunction
  repeat' (first
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_emit _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_slot _ _ _ _
    | exact tail_memoryAt _ _ _ _ _
    | exact tail_constant _ _
    | exact tail_ingress _
    | exact tail_parameterRegister _ _
    | exact tail_statement _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | (refine tail_forIn _ _ _ (fun value acc => ?_))
    | apply tail_if
    | (dsimp only; split)
    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
    | (intro head tail; rfl))

#print axioms tail_lowerFunction
end Validator.Lower.FragmentV1.Simulation.Statements
