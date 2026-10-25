import S4Homes.Statements
import S4Homes.R4.SyntaxExpressionBuilder

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/StatementBuilder.lean`; S3 source stays unchanged.
[inferred] Statement and call builders preserve their reverse-list prefix.
These are syntax-only facts and use no statement or call execution theorem.
-- @ref LLP 0002.003#34-producers — retain the emitted boundary prefix across every statement form.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4.Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false
attribute [local irreducible] Growing StateT.bind StateT.pure StateT.lift expression statement

theorem growing_addNode (ctx : Context) (path : List Nat) (source : ControlPoint)
    (startLabel endLabel : String) (exits : Exits) :
    Growing (addNode ctx path source startLabel endLabel exits) := by
  apply growing_modify
  intro s
  exact ⟨⟨[],rfl⟩,⟨[_],rfl⟩,⟨[],rfl⟩⟩

theorem growing_addCall (site : SymbolicCall) :
    Growing (modify fun s => {s with calls := site::s.calls}) := by
  apply growing_modify
  intro s
  exact ⟨⟨[],rfl⟩,⟨[],rfl⟩,⟨[_],rfl⟩⟩

theorem growing_spill (frame : FunctionFrame) (load : Bool) : Growing (spill frame load) := by
  unfold spill
  apply growing_bind _ _ ?_ (fun _ => growing_pure _)
  apply growing_forIn
  intro home init
  split
  · exact growing_bind _ _ (growing_slot _ _ _ _) (fun _ => growing_pure _)
  · exact growing_pure _

theorem growing_fieldAddress (ctx : Context) (buffer : Name) (layout : Layout) (field : Field) :
    Growing (fieldAddress ctx buffer layout field) := by
  unfold fieldAddress
  repeat' first
    | exact growing_pure _
    | exact growing_ins _
    | exact growing_constant _ _
    | exact growing_add _ _ _
    | exact growing_bufferPart _ _ _ _
    | apply growing_bind
    | (intro)
    | split

theorem growing_prepareArgument (ctx : Context) (callee : FunctionFrame) (param : Param) (arg : CallArg) :
    Growing (prepareArgument ctx callee param arg) := by
  cases param <;> cases arg <;> rewrite [prepareArgument]
  all_goals try { dsimp only }
  all_goals repeat' first
    | contradiction
    | exact growing_pure _
    | exact growing_expression _ _ _
    | exact growing_slot _ _ _ _
    | exact growing_homePointer _ _ _
    | exact growing_bufferPart _ _ _ _
    | exact growing_throw _
    | exact growing_lift _
    | apply growing_forIn
    | apply growing_bind
    | (intro)
    | split

theorem growing_call (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (dst : List Name) (name : Name) (args : List CallArg) :
    Growing (call ctx path continuation dst name args) := by
  unfold call
  repeat' first
    | contradiction
    | exact growing_pure _
    | exact growing_emit _
    | exact growing_fresh
    | exact growing_mark _
    | exact growing_addCall _
    | exact growing_spill _ _
    | exact growing_prepareArgument _ _ _ _
    | exact growing_slot _ _ _ _
    | exact growing_writeHome _ _ _ _
    | exact growing_throw _
    | exact growing_lift _
    | apply growing_forIn
    | apply growing_bind
    | (intro)
    | split

theorem growing_statement (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) : Growing (statement ctx path exits continuation stmt) := by
  cases stmt
  case' seq first second =>
    have firstGrow (path : List Nat) (exits : Exits) (continuation : ControlPoint) :=
      growing_statement ctx path exits continuation first
    have secondGrow (path : List Nat) (exits : Exits) (continuation : ControlPoint) :=
      growing_statement ctx path exits continuation second
  case' ite prep condition yes no =>
    have prepGrow (path : List Nat) (exits : Exits) (continuation : ControlPoint) :=
      growing_statement ctx path exits continuation prep
    have yesGrow (path : List Nat) (exits : Exits) (continuation : ControlPoint) :=
      growing_statement ctx path exits continuation yes
    have noGrow (path : List Nat) (exits : Exits) (continuation : ControlPoint) :=
      growing_statement ctx path exits continuation no
  case' «while» prep condition ann body =>
    have prepGrow (path : List Nat) (exits : Exits) (continuation : ControlPoint) :=
      growing_statement ctx path exits continuation prep
    have bodyGrow (path : List Nat) (exits : Exits) (continuation : ControlPoint) :=
      growing_statement ctx path exits continuation body
  all_goals rewrite [statement.eq_def]
  all_goals try { dsimp only }
  all_goals repeat' first
    | contradiction
    | exact firstGrow _ _ _
    | exact secondGrow _ _ _
    | exact prepGrow _ _ _
    | exact yesGrow _ _ _
    | exact noGrow _ _ _
    | exact bodyGrow _ _ _
    | exact growing_pure _
    | exact growing_ins _
    | exact growing_emit _
    | exact growing_fresh
    | exact growing_mark _
    | exact growing_addNode _ _ _ _ _ _
    | exact growing_expression _ _ _
    | exact growing_call _ _ _ _ _ _
    | exact growing_fieldAddress _ _ _ _
    | exact growing_memoryAt _ _ _ _ _
    | exact growing_slot _ _ _ _
    | exact growing_writeHome _ _ _ _
    | exact growing_throw _
    | exact growing_lift _
    | apply growing_forIn
    | apply growing_bind
    | (intro)
    | split
termination_by structural stmt

#print axioms growing_prepareArgument
#print axioms growing_call
#print axioms growing_statement
end Validator.Lower.FragmentV1.S4Homes.R4.Syntax
