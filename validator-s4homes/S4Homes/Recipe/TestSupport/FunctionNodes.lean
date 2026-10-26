import S4Homes.Recipe.TestSupport.NodeKeys
import S4Homes.R3.TestSupport.FunctionNodes
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
open R3.TestSupport
open Simulation.Statements (bind_ok NodeKey statementKeys)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
open Simulation.Statements (bind_ok NodeKey statementKeys)
attribute [local irreducible] recipeExpression recipeStatement

attribute [local irreducible] R3.TestSupport.NodeCode R3.TestSupport.NoNodes

theorem function_nodeKeys (p : Program) (allocation : AllocationCandidate) (fn : Function) :
    R3.TestSupport.NodeCode (recipeFunction atomicWide p allocation fn)
      (statementKeys fn.name [] fn.body ++ [(fn.name, [], .endFunction)]) := by
  unfold recipeFunction
  repeat' (first
    | (refine R3.TestSupport.nodeCode_cons _ _ _ _ ?_ ?_
       · exact R3.TestSupport.nodeCode_addNode _ _ _ _ _ _)
    | (refine R3.TestSupport.nodeCode_prefix _ _ _ ?_ ?_
       · first
          | exact R3.TestSupport.nodes_pure _
          | exact R3.TestSupport.nodes_lift _
          | exact R3.TestSupport.nodes_emit _
          | exact R3.TestSupport.nodes_slot _ _ _ _
          | exact R3.TestSupport.nodes_memoryAt _ _ _ _ _
          | exact R3.TestSupport.nodes_constant _ _
          | exact R3.TestSupport.nodes_ingress _
          | exact R3.TestSupport.nodes_initializeLocals _ _
          | exact R3.TestSupport.nodes_initializeParams _ _ _)
    | (refine R3.TestSupport.nodeCode_bind _ _ _ _ ?_ ?_
       · exact statement_nodeKeys _ _ _ _ _)
    | apply R3.TestSupport.nodeCode_if
    | apply R3.TestSupport.nodeCode_of_noNodes
    | exact R3.TestSupport.nodes_pure _
    | exact R3.TestSupport.nodes_lift _
    | exact R3.TestSupport.nodes_emit _
    | exact R3.TestSupport.nodes_slot _ _ _ _
    | exact R3.TestSupport.nodes_memoryAt _ _ _ _ _
    | exact R3.TestSupport.nodes_constant _ _
    | exact R3.TestSupport.nodes_ingress _
    | exact R3.TestSupport.nodes_parameterRegister _ _ _
    | (refine R3.TestSupport.nodes_bind _ _ ?_ (fun value => ?_))
    | (refine R3.TestSupport.nodes_forIn _ _ _ (fun value acc => ?_))
    | apply R3.TestSupport.nodes_if
    | (intro value)
    | (dsimp only; split)
    | (simp only [Std.Legacy.Range.forIn_eq_forIn_range'])
    | (intro input value output h; cases h <;> rfl))

#print axioms function_nodeKeys
end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
