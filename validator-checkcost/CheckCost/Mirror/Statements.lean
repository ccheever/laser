import CheckCost.Mirror.Expressions

-- @ref LLP 0010.002#3-stages — transport node/call metadata and structured control.
namespace CheckCost.Mirror
open Validator Validator.Showcase.FragmentV1 Validator.Lower.FragmentV1
open ConcreteCertificate (state item node call)
set_option maxRecDepth 10000
set_option maxHeartbeats 400000
set_option linter.unusedSimpArgs false

theorem addNode_eq (ctx : Lower.FragmentV1Alloc.Context) (path : List Nat) (source : ControlPoint)
    (startLabel endLabel : String) (e : Lower.FragmentV1Alloc.Exits) :
    Related (Certificate.addNode (context ctx) path source startLabel endLabel (exits e))
      (Lower.FragmentV1Alloc.addNode ctx path source startLabel endLabel e) := by
  intro s
  rfl

theorem addCall_eq (caller callee : Name) (path : List Nat) (label : String) (continuation : ControlPoint) :
    Related
      (modify fun s => {s with calls := Certificate.SymbolicCall.mk caller callee path label continuation :: s.calls})
      (modify fun s => {s with calls := Lower.FragmentV1Alloc.SymbolicCall.mk caller callee path label continuation :: s.calls}) := by
  intro s
  rfl

theorem fieldLayout_eq (ctx : Lower.FragmentV1Alloc.Context) (buffer field : Name) :
    Certificate.fieldLayout (context ctx) buffer field = Lower.FragmentV1Alloc.fieldLayout ctx buffer field := rfl

theorem fieldAddress_eq (ctx : Lower.FragmentV1Alloc.Context) (buffer : Name) (layout : Layout) (field : Field) :
    Related (Certificate.fieldAddress (context ctx) buffer layout field) (Lower.FragmentV1Alloc.fieldAddress ctx buffer layout field) := by
  unfold Certificate.fieldAddress Lower.FragmentV1Alloc.fieldAddress
  repeat' first
    | apply addNode_eq
    | apply addCall_eq
    | mirror_step

theorem prepareArgument_eq (ctx : Lower.FragmentV1Alloc.Context) (callee : FunctionFrame) (param : Param) (arg : CallArg) :
    Related (Certificate.prepareArgument (context ctx) callee param arg) (Lower.FragmentV1Alloc.prepareArgument ctx callee param arg) := by
  unfold Certificate.prepareArgument Lower.FragmentV1Alloc.prepareArgument
  repeat' first
    | apply addNode_eq
    | apply addCall_eq
    | apply fieldAddress_eq
    | mirror_step

theorem call_eq (ctx : Lower.FragmentV1Alloc.Context) (path : List Nat) (continuation : ControlPoint) (dst : List Name) (name : Name) (args : List CallArg) :
    Related (Certificate.call (context ctx) path continuation dst name args) (Lower.FragmentV1Alloc.call ctx path continuation dst name args) := by
  unfold Certificate.call Lower.FragmentV1Alloc.call
  repeat' first
    | apply addNode_eq
    | apply addCall_eq
    | apply fieldAddress_eq
    | apply prepareArgument_eq
    | mirror_step

#print axioms addNode_eq
#print axioms addCall_eq
#print axioms fieldAddress_eq
#print axioms prepareArgument_eq
#print axioms call_eq
end CheckCost.Mirror
