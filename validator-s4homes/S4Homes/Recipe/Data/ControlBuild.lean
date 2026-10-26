import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Build

/-!
[observed] Syntax port of `S4Homes/R3/Data/ControlBuild.lean` to the atomic recipe builder.

[inferred] Statement recipes preserve previously emitted code and metadata.
This extends recipeExpression isolation through nested recipeStatement builders, including
the call/return syntax whose execution is owned by the frame proof lane.
-- @ref LLP 0002.003#34-producers — retain syntactic substreams across structured recipe composition.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

theorem tail_homePointer (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    Tail (homePointer frame home dst) := by
  unfold homePointer
  split
  · exact tail_slot _ _ _ _
  · exact tail_bind _ _ (tail_constant _ _) (fun _ => tail_emit _)

theorem tail_spill (frame : FunctionFrame) (load : Bool) : Tail (spill frame load) := by
  unfold spill
  apply tail_bind
  · apply tail_forIn
    intro home acc
    split
    · exact tail_bind _ _ (tail_slot _ _ _ _) (fun _ => tail_pure _)
    · exact tail_pure _
  · intro _; exact tail_pure _

theorem tail_prepareArgument (ctx : Context) (callee : FunctionFrame) (param : Param) (arg : CallArg) :
    Tail (recipePrepareArgument ctx callee param arg) := by
  unfold recipePrepareArgument
  split
  all_goals (repeat' (first
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_expression _ _ _
    | exact tail_slot _ _ _ _
    | exact tail_homePointer _ _ _
    | exact tail_bufferPart _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | (refine tail_forIn _ _ _ (fun value acc => ?_))
    | apply tail_if
    | (dsimp only; split)
    | (intro head tail; rfl)))

theorem tail_call (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (destinations : List Name) (name : Name) (args : List CallArg) :
    Tail (S4Homes.recipeCall ctx path continuation destinations name args) := by
  unfold S4Homes.recipeCall
  repeat' (first
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_spill _ _
    | exact tail_freshLabel
    | exact tail_emit _
    | exact tail_slot _ _ _ _
    | exact tail_writeHome _ _ _ _
    | exact tail_prepareArgument _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | (refine tail_forIn _ _ _ (fun value acc => ?_))
    | apply tail_if
    | (dsimp only; split)
    | (intro head tail; rfl))

attribute [local irreducible] recipeExpression

theorem tail_statement (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) : Tail (recipeStatement ctx path exits continuation stmt) := by
  induction stmt generalizing path exits continuation
  all_goals rw [recipeStatement]
  all_goals (repeat' (first
    | assumption
    | apply_assumption
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_freshLabel
    | exact tail_emit _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_expression _ _ _
    | exact tail_writeHome _ _ _ _
    | exact tail_slot _ _ _ _
    | exact tail_memoryAt _ _ _ _ _
    | exact tail_fieldAddress _ _ _ _
    | exact tail_call _ _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | (refine tail_forIn _ _ _ (fun value acc => ?_))
    | apply tail_if
    | (dsimp only; split)
    | (intro head tail; rfl)))

#print axioms tail_statement
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
