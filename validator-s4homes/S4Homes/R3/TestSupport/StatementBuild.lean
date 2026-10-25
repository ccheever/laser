import S4Homes.R3.TestSupport.Build

import S4Homes.R3.Contracts

/-!
[observed] Transport of S3 `Simulation/Statements/StatementBuild.lean` to the
configured executable builder. Only the S4 syntax representation is changed.
-- @ref LLP 0002.003#118-s4-the-route — reuse the proved S3 control proof for configured recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

theorem tail_homePointer (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    Tail (homePointer frame home dst) := by
  unfold homePointer
  split
  · exact tail_slot _ _ _ _
  · exact tail_bind _ _ (tail_constant _ _) (fun _ => tail_emit _)

theorem tail_fieldAddress (ctx : Context) (buffer : Name) (layout : Layout) (field : Field) :
    Tail (fieldAddress ctx buffer layout field) := by
  unfold fieldAddress
  repeat' (first
    | exact tail_pure _
    | exact tail_constant _ _
    | exact tail_emit _
    | exact tail_bufferPart _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | apply tail_if)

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
    Tail (prepareArgument ctx callee param arg) := by
  unfold prepareArgument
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
    Tail (S4Homes.call ctx path continuation destinations name args) := by
  unfold S4Homes.call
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

attribute [local irreducible] expression

theorem tail_statement (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) : Tail (statement ctx path exits continuation stmt) := by
  induction stmt generalizing path exits continuation
  all_goals rw [statement]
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
end Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
