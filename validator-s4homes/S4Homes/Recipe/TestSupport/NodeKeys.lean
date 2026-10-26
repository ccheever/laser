import S4Homes.Recipe.TestSupport.DataMetadata
import S4Homes.R3.Contracts
import Validator.Lower.FragmentV1.Simulation.Statements.NodeKeys
import S4Homes.R3.TestSupport.NodeKeys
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
theorem statement_nodeKeys (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) :
    R3.TestSupport.NodeCode (recipeStatement ctx path exits continuation stmt) (statementKeys ctx.fn.name path stmt) := by
  induction stmt generalizing path exits continuation
  all_goals rw [recipeStatement, statementKeys]
  all_goals try simp only [List.append_assoc, List.nil_append, List.cons_append]
  all_goals (repeat' (first
    | contradiction
    | apply_assumption
    | (refine R3.TestSupport.nodeCode_cons _ _ _ _ ?_ ?_
       · exact R3.TestSupport.nodeCode_addNode _ _ _ _ _ _)
    | (refine R3.TestSupport.nodeCode_prefix _ _ _ ?_ ?_
       · first
          | exact R3.TestSupport.nodes_pure _
          | exact R3.TestSupport.nodes_lift _
          | exact R3.TestSupport.nodes_freshLabel
          | exact R3.TestSupport.nodes_emit _
          | exact nodes_expression _ _ _
          | exact R3.TestSupport.nodes_writeHome _ _ _ _
          | exact R3.TestSupport.nodes_slot _ _ _ _
          | exact R3.TestSupport.nodes_fieldAddress _ _ _ _
          | exact R3.TestSupport.nodes_memoryAt _ _ _ _ _
          | exact nodes_call _ _ _ _ _ _)
    | (refine R3.TestSupport.nodeCode_suffix _ _ _ ?_ ?_
       · apply_assumption)
    | (refine R3.TestSupport.nodeCode_bind _ _ _ _ ?_ ?_
       · apply_assumption)
    | apply R3.TestSupport.nodeCode_of_noNodes
    | exact R3.TestSupport.nodes_pure _
    | exact R3.TestSupport.nodes_lift _
    | exact R3.TestSupport.nodes_emit _
    | exact R3.TestSupport.nodes_freshLabel
    | exact nodes_expression _ _ _
    | exact R3.TestSupport.nodes_writeHome _ _ _ _
    | exact R3.TestSupport.nodes_slot _ _ _ _
    | exact R3.TestSupport.nodes_memoryAt _ _ _ _ _
    | exact R3.TestSupport.nodes_fieldAddress _ _ _ _
    | exact nodes_call _ _ _ _ _ _
    | (refine R3.TestSupport.nodes_bind _ _ ?_ (fun value => ?_))
    | (refine R3.TestSupport.nodes_forIn _ _ _ (fun value acc => ?_))
    | apply R3.TestSupport.nodes_if
    | (intro value)
    | (dsimp only; split)
    | (intro input value output h; cases h <;> rfl)))

#print axioms statement_nodeKeys
end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
