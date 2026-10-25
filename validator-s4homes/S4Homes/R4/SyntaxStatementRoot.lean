import S4Homes.Statements
import S4Homes.R4.SyntaxStatementBuilder

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/StatementRoot.lean`; S3 source stays unchanged.
[inferred] The first source node and its label survive all remaining body
lowering. This supplies the root control point without assuming a runtime PC
or importing a statement simulation theorem.
-- @ref LLP 0002.003#34-producers — locate the body entry after the actual physical prologue.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4.Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
set_option Elab.async false

def markedStatement (ctx : Context) (path : List Nat) (exits : Exits) (stmt : Stmt)
    (s : BuildState) : BuildState :=
  { s with
    fresh := s.fresh+2
    items := .label ("L"++toString s.fresh) :: s.items,
    nodes := ⟨ctx.fn.name,path,.statement stmt,"L"++toString s.fresh,
      "L"++toString (s.fresh+1),exits.returned,exits.broken,exits.continued⟩ :: s.nodes}

theorem marked_prefix (ctx : Context) (path : List Nat) (exits : Exits) (stmt : Stmt)
    (tail : Label → Label → Build Unit) (s t : BuildState)
    (hg : ∀ start finish, Growing (tail start finish))
    (h : (do
      let start ← freshLabel
      let finish ← freshLabel
      mark start
      addNode ctx path (.statement stmt) start finish exits
      tail start finish).run s = .ok ((),t)) :
    Extends (markedStatement ctx path exits stmt s) t := by
  unfold Growing at hg
  apply hg ("L"++toString s.fresh) ("L"++toString (s.fresh+1)) _ () t
  exact h

attribute [local irreducible] Growing StateT.bind StateT.pure StateT.lift expression statement

theorem statement_root_extends (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) (s t : BuildState)
    (h : (statement ctx path exits continuation stmt).run s = .ok ((),t)) :
    Extends (markedStatement ctx path exits stmt s) t := by
  rewrite [statement.eq_def] at h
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
end Validator.Lower.FragmentV1.S4Homes.R4.Syntax
