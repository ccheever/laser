import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Metadata

/-!
[observed] Syntax port of `S4Homes/R3/Data/DataMetadata.lean` to the atomic recipe builder.

[inferred] Data, argument and call recipe syntax creates no structural nodes.
Call-boundary metadata is distinct from the recipeStatement-node list.
-- @ref LLP 0002.003#34-producers — separate structural node generation from data and frame recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
attribute [local irreducible] recipeExpression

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
    NoNodes (recipePrepareArgument ctx callee param arg) := by
  unfold recipePrepareArgument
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
    NoNodes (S4Homes.recipeCall ctx path continuation destinations name args) := by
  unfold S4Homes.recipeCall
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
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
