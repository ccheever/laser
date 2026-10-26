import S4Homes.Recipe.TestSupport.Build
import S4Homes.R3.Contracts
import S4Homes.R3.TestSupport.StatementBuild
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
theorem tail_prepareArgument (ctx : Context) (callee : FunctionFrame) (param : Param) (arg : CallArg) :
    R3.TestSupport.Tail (recipePrepareArgument ctx callee param arg) := by
  unfold recipePrepareArgument
  split
  all_goals (repeat' (first
    | exact R3.TestSupport.tail_pure _
    | exact R3.TestSupport.tail_lift _
    | exact tail_expression _ _ _
    | exact R3.TestSupport.tail_slot _ _ _ _
    | exact R3.TestSupport.tail_homePointer _ _ _
    | exact R3.TestSupport.tail_bufferPart _ _ _ _
    | (refine R3.TestSupport.tail_bind _ _ ?_ (fun value => ?_))
    | (refine R3.TestSupport.tail_forIn _ _ _ (fun value acc => ?_))
    | apply R3.TestSupport.tail_if
    | (dsimp only; split)
    | (intro head tail; rfl)))

theorem tail_call (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (destinations : List Name) (name : Name) (args : List CallArg) :
    R3.TestSupport.Tail (S4Homes.recipeCall ctx path continuation destinations name args) := by
  unfold S4Homes.recipeCall
  repeat' (first
    | exact R3.TestSupport.tail_pure _
    | exact R3.TestSupport.tail_lift _
    | exact R3.TestSupport.tail_spill _ _
    | exact R3.TestSupport.tail_freshLabel
    | exact R3.TestSupport.tail_emit _
    | exact R3.TestSupport.tail_slot _ _ _ _
    | exact R3.TestSupport.tail_writeHome _ _ _ _
    | exact tail_prepareArgument _ _ _ _
    | (refine R3.TestSupport.tail_bind _ _ ?_ (fun value => ?_))
    | (refine R3.TestSupport.tail_forIn _ _ _ (fun value acc => ?_))
    | apply R3.TestSupport.tail_if
    | (dsimp only; split)
    | (intro head tail; rfl))

attribute [local irreducible] recipeExpression

theorem tail_statement (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) : R3.TestSupport.Tail (recipeStatement ctx path exits continuation stmt) := by
  induction stmt generalizing path exits continuation
  all_goals rw [recipeStatement]
  all_goals (repeat' (first
    | assumption
    | apply_assumption
    | exact R3.TestSupport.tail_pure _
    | exact R3.TestSupport.tail_lift _
    | exact R3.TestSupport.tail_freshLabel
    | exact R3.TestSupport.tail_emit _
    | exact R3.TestSupport.tail_addNode _ _ _ _ _ _
    | exact tail_expression _ _ _
    | exact R3.TestSupport.tail_writeHome _ _ _ _
    | exact R3.TestSupport.tail_slot _ _ _ _
    | exact R3.TestSupport.tail_memoryAt _ _ _ _ _
    | exact R3.TestSupport.tail_fieldAddress _ _ _ _
    | exact tail_call _ _ _ _ _ _
    | (refine R3.TestSupport.tail_bind _ _ ?_ (fun value => ?_))
    | (refine R3.TestSupport.tail_forIn _ _ _ (fun value acc => ?_))
    | apply R3.TestSupport.tail_if
    | (dsimp only; split)
    | (intro head tail; rfl)))

#print axioms tail_statement
end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
