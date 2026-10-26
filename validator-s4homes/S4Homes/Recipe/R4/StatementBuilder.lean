import S4Homes.Recipe.R4.ExpressionBuilder
import S4Homes.R4.SyntaxStatementBuilder

/-!
[observed] Ports the matching proved `S4Homes/R4/SyntaxStatementBuilder.lean` row.
[inferred] Only the expression/statement builder selects the atomic recipe;
the allocator state, primitive syntax laws and runtime relation are reused.
-- @ref LLP 0002.003#118-s4-the-route — transport proved homes rows to atomic operands.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R4.Syntax
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

attribute [local irreducible] Growing StateT.bind StateT.pure StateT.lift recipeExpression recipeStatement

theorem growing_prepareArgument (ctx : Context) (callee : FunctionFrame) (param : Param) (arg : CallArg) :
    Growing (recipePrepareArgument ctx callee param arg) := by
  cases param <;> cases arg <;> rewrite [recipePrepareArgument]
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
    Growing (recipeCall ctx path continuation dst name args) := by
  unfold recipeCall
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
    (continuation : ControlPoint) (stmt : Stmt) : Growing (recipeStatement ctx path exits continuation stmt) := by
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
  all_goals rewrite [recipeStatement.eq_def]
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
end Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
