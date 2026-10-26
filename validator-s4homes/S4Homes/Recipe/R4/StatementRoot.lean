import S4Homes.Recipe.R4.StatementBuilder
import S4Homes.R4.SyntaxStatementRoot

/-!
[observed] Ports the matching proved `S4Homes/R4/SyntaxStatementRoot.lean` row.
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

theorem statement_root_extends (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) (s t : BuildState)
    (h : (recipeStatement ctx path exits continuation stmt).run s = .ok ((),t)) :
    Extends (markedStatement ctx path exits stmt s) t := by
  rewrite [recipeStatement.eq_def] at h
  apply marked_prefix ctx path exits stmt _ s t ?_ h
  intro start finish
  cases stmt <;> dsimp only
  all_goals repeat' first
    | contradiction
    | exact growing_pure _
    | exact growing_ins _
    | exact growing_emit _
    | exact growing_fresh
    | exact growing_mark _
    | exact growing_addNode _ _ _ _ _ _
    | exact growing_expression _ _ _
    | exact growing_statement _ _ _ _ _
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

#print axioms marked_prefix
#print axioms statement_root_extends
end Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
