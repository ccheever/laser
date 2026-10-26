import S4Homes.Recipe.TestSupport.Metadata
import S4Homes.R3.Contracts
import S4Homes.R3.TestSupport.DataMetadata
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
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
theorem nodes_prepareArgument (ctx : Context) (callee : FunctionFrame) (param : Param) (arg : CallArg) :
    R3.TestSupport.NoNodes (recipePrepareArgument ctx callee param arg) := by
  unfold recipePrepareArgument
  split
  all_goals (repeat' (first
    | exact R3.TestSupport.nodes_pure _
    | exact R3.TestSupport.nodes_lift _
    | exact nodes_expression _ _ _
    | exact R3.TestSupport.nodes_slot _ _ _ _
    | exact R3.TestSupport.nodes_homePointer _ _ _
    | exact R3.TestSupport.nodes_bufferPart _ _ _ _
    | (refine R3.TestSupport.nodes_bind _ _ ?_ (fun value => ?_))
    | (refine R3.TestSupport.nodes_forIn _ _ _ (fun value acc => ?_))
    | apply R3.TestSupport.nodes_if
    | (dsimp only; split)
    | (intro input value output h; cases h <;> rfl)))

theorem nodes_call (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (destinations : List Name) (name : Name) (args : List CallArg) :
    R3.TestSupport.NoNodes (S4Homes.recipeCall ctx path continuation destinations name args) := by
  unfold S4Homes.recipeCall
  repeat' (first
    | exact R3.TestSupport.nodes_pure _
    | exact R3.TestSupport.nodes_lift _
    | exact R3.TestSupport.nodes_spill _ _
    | exact R3.TestSupport.nodes_freshLabel
    | exact R3.TestSupport.nodes_emit _
    | exact R3.TestSupport.nodes_slot _ _ _ _
    | exact R3.TestSupport.nodes_writeHome _ _ _ _
    | exact nodes_prepareArgument _ _ _ _
    | (refine R3.TestSupport.nodes_bind _ _ ?_ (fun value => ?_))
    | (refine R3.TestSupport.nodes_forIn _ _ _ (fun value acc => ?_))
    | apply R3.TestSupport.nodes_if
    | (dsimp only; split)
    | (intro input value output h; cases h <;> rfl))

#print axioms nodes_call
end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
