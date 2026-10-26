import S4Homes.R3.TestSupport.Metadata

import S4Homes.R3.Contracts

/-!
[observed] Transport of S3 `Simulation/Statements/DataMetadata.lean` to the
configured executable builder. Only the S4 syntax representation is changed.
-- @ref LLP 0002.003#118-s4-the-route — reuse the proved S3 control proof for configured recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
attribute [local irreducible] expression

theorem nodes_homePointer (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    NoNodes (homePointer frame home dst) := by
  unfold homePointer
  split
  · exact nodes_slot _ _ _ _
  · exact nodes_bind _ _ (nodes_constant _ _) (fun _ => nodes_emit _)

theorem nodes_fieldAddress (ctx : Context) (buffer : Name) (layout : Layout) (field : Field) :
    NoNodes (fieldAddress ctx buffer layout field) := by
  unfold fieldAddress
  repeat' (first
    | exact nodes_pure _
    | exact nodes_constant _ _
    | exact nodes_emit _
    | exact nodes_bufferPart _ _ _ _
    | (refine nodes_bind _ _ ?_ (fun value => ?_))
    | apply nodes_if)

theorem nodes_spill (frame : FunctionFrame) (load : Bool) : NoNodes (spill frame load) := by
  unfold spill
  apply nodes_bind
  · apply nodes_forIn
    intro home acc
    split
    · exact nodes_bind _ _ (nodes_slot _ _ _ _) (fun _ => nodes_pure _)
    · exact nodes_pure _
  · intro _; exact nodes_pure _

theorem nodes_prepareArgument (ctx : Context) (callee : FunctionFrame) (param : Param) (arg : CallArg) :
    NoNodes (prepareArgument ctx callee param arg) := by
  unfold prepareArgument
  split
  all_goals (repeat' (first
    | exact nodes_pure _
    | exact nodes_lift _
    | exact nodes_expression _ _ _
    | exact nodes_slot _ _ _ _
    | exact nodes_homePointer _ _ _
    | exact nodes_bufferPart _ _ _ _
    | (refine nodes_bind _ _ ?_ (fun value => ?_))
    | (refine nodes_forIn _ _ _ (fun value acc => ?_))
    | apply nodes_if
    | (dsimp only; split)
    | (intro input value output h; cases h <;> rfl)))

theorem nodes_call (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (destinations : List Name) (name : Name) (args : List CallArg) :
    NoNodes (S4Homes.call ctx path continuation destinations name args) := by
  unfold S4Homes.call
  repeat' (first
    | exact nodes_pure _
    | exact nodes_lift _
    | exact nodes_spill _ _
    | exact nodes_freshLabel
    | exact nodes_emit _
    | exact nodes_slot _ _ _ _
    | exact nodes_writeHome _ _ _ _
    | exact nodes_prepareArgument _ _ _ _
    | (refine nodes_bind _ _ ?_ (fun value => ?_))
    | (refine nodes_forIn _ _ _ (fun value acc => ?_))
    | apply nodes_if
    | (dsimp only; split)
    | (intro input value output h; cases h <;> rfl))

#print axioms nodes_call
end Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
