import S4Homes.Recipe.Control.NodeCode
import S4Homes.R3.Control.FunctionNodes
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
open R3.Control
open Simulation.Statements
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
attribute [local irreducible] S4Homes.recipeExpression S4Homes.recipeStatement

attribute [local irreducible] R3.Control.NodeCode R3.Control.NoNodes

theorem function_nodeKeys (options : LoweringOptions) (p : Program) (allocation : AllocationCandidate) (fn : Function) :
    R3.Control.NodeCode (S4Homes.recipeFunction options p allocation fn)
      (statementKeys fn.name [] fn.body ++ [(fn.name, [], .endFunction)]) := by
  unfold S4Homes.recipeFunction
  repeat' (first
    | (refine R3.Control.nodeCode_cons _ _ _ _ ?_ ?_
       · exact R3.Control.nodeCode_addNode _ _ _ _ _ _)
    | (refine R3.Control.nodeCode_prefix _ _ _ ?_ ?_
       · first
          | exact R3.Control.nodes_pure _
          | exact R3.Control.nodes_lift _
          | exact R3.Control.nodes_emit _
          | exact R3.Control.nodes_slot _ _ _ _
          | exact R3.Control.nodes_memoryAt _ _ _ _ _
          | exact R3.Control.nodes_constant _ _
          | exact R3.Control.nodes_ingress _
          | exact R3.Control.nodes_initializeLocals _ _
          | exact R3.Control.nodes_initializeParams _ _ _)
    | (refine R3.Control.nodeCode_bind _ _ _ _ ?_ ?_
       · exact statement_nodeKeys _ _ _ _ _)
    | apply R3.Control.nodeCode_if
    | apply R3.Control.nodeCode_of_noNodes
    | exact R3.Control.nodes_pure _
    | exact R3.Control.nodes_lift _
    | exact R3.Control.nodes_emit _
    | exact R3.Control.nodes_slot _ _ _ _
    | exact R3.Control.nodes_memoryAt _ _ _ _ _
    | exact R3.Control.nodes_constant _ _
    | exact R3.Control.nodes_ingress _
    | exact R3.Control.nodes_parameterRegister _ _ _
    | (refine R3.Control.nodes_bind _ _ ?_ (fun value => ?_))
    | (refine R3.Control.nodes_forIn _ _ _ (fun value acc => ?_))
    | apply R3.Control.nodes_if
    | (intro value)
    | (dsimp only; split)
    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
    | (intro input value output h; cases h <;> rfl))

#print axioms function_nodeKeys
end Validator.Lower.FragmentV1.S4Homes.Recipe.Control
