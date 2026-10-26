import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.NodeKeys

/-!
[observed] Syntax port of `S4Homes/R3/Data/FunctionNodes.lean` to the atomic recipe builder.

[inferred] Function wrapping contributes exactly one end-function node around
its recipeStatement tree. Prologue, argument capture, register initialization and
egress contribute no structural nodes.
-- @ref LLP 0002.003#34-producers — identify the complete function node stream in the certificate.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
attribute [local irreducible] recipeExpression recipeStatement

theorem nodes_ingress (ctx : Context) : NoNodes (ingress ctx) := by
  unfold ingress
  repeat' (first
    | exact nodes_pure _
    | exact nodes_lift _
    | exact nodes_slot _ _ _ _
    | exact nodes_memoryAt _ _ _ _ _
    | exact nodes_constant _ _
    | exact nodes_emit _
    | (refine nodes_bind _ _ ?_ (fun value => ?_))
    | (refine nodes_forIn _ _ _ (fun value acc => ?_))
    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range']))

theorem nodes_parameterRegister (options : LoweringOptions) (frame : FunctionFrame) (param : Param) : NoNodes
    (match param with
    | .value name => do
      let h ← liftM (home frame name)
      if let some reg := h.register then
        memoryAt true (← if options.wideHomes then pure .x else sizeOf h.ty) (homeRegister reg) 6 (frame.offset+h.offset)
      pure (ForInStep.yield PUnit.unit)
    | _ => pure (ForInStep.yield PUnit.unit)) := by
  cases param
  all_goals (repeat' (first
    | exact nodes_pure _
    | exact nodes_lift _
    | exact nodes_memoryAt _ _ _ _ _
    | (refine nodes_bind _ _ ?_ (fun value => ?_))
    | apply nodes_if
    | (dsimp only; split)))

theorem nodes_initializeLocals (fn : Function) (frame : FunctionFrame) : NoNodes
    (forIn frame.homes PUnit.unit fun home _ => do
      let parameter := fn.params.any fun param => match param with
        | .value name => name == home.name
        | .inout names => names.contains home.name
        | .buffer _ => false
      if !parameter then slot false 0 frame home.offset
      pure (ForInStep.yield PUnit.unit)) := by
  apply nodes_forIn
  intro home acc
  dsimp only
  split
  · exact nodes_bind _ _ (nodes_slot _ _ _ _) (fun _ => nodes_pure _)
  · exact nodes_pure _

theorem nodes_initializeParams (options : LoweringOptions) (fn : Function) (frame : FunctionFrame) : NoNodes
    (forIn fn.params PUnit.unit fun param _ => match param with
    | .value name => do
      let h ← liftM (home frame name)
      if let some reg := h.register then
        memoryAt true (← if options.wideHomes then pure .x else sizeOf h.ty) (homeRegister reg) 6 (frame.offset+h.offset)
      pure (ForInStep.yield PUnit.unit)
    | _ => pure (ForInStep.yield PUnit.unit)) := by
  apply nodes_forIn
  intro param acc
  exact nodes_parameterRegister _ _ _

attribute [local irreducible] NodeCode NoNodes

theorem function_nodeKeys (options : LoweringOptions) (p : Program) (allocation : AllocationCandidate) (fn : Function) :
    NodeCode (recipeFunction options p allocation fn)
      (statementKeys fn.name [] fn.body ++ [(fn.name, [], .endFunction)]) := by
  unfold recipeFunction
  repeat' (first
    | (refine nodeCode_cons _ _ _ _ ?_ ?_
       · exact nodeCode_addNode _ _ _ _ _ _)
    | (refine nodeCode_prefix _ _ _ ?_ ?_
       · first
          | exact nodes_pure _
          | exact nodes_lift _
          | exact nodes_emit _
          | exact nodes_slot _ _ _ _
          | exact nodes_memoryAt _ _ _ _ _
          | exact nodes_constant _ _
          | exact nodes_ingress _
          | exact nodes_initializeLocals _ _
          | exact nodes_initializeParams _ _ _)
    | (refine nodeCode_bind _ _ _ _ ?_ ?_
       · exact statement_nodeKeys _ _ _ _ _)
    | apply nodeCode_if
    | apply nodeCode_of_noNodes
    | exact nodes_pure _
    | exact nodes_lift _
    | exact nodes_emit _
    | exact nodes_slot _ _ _ _
    | exact nodes_memoryAt _ _ _ _ _
    | exact nodes_constant _ _
    | exact nodes_ingress _
    | exact nodes_parameterRegister _ _ _
    | (refine nodes_bind _ _ ?_ (fun value => ?_))
    | (refine nodes_forIn _ _ _ (fun value acc => ?_))
    | apply nodes_if
    | (intro value)
    | (dsimp only; split)
    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
    | (intro input value output h; cases h <;> rfl))

#print axioms function_nodeKeys
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
