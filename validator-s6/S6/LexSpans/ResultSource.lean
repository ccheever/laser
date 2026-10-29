import S6.LexSpans.OutputView
import S6.LexSpans.Syntax
import Validator.Showcase.LexerCore.RootObservation.Code

/-!
[inferred] LexOut is built in its actual declaration order. Its shorthand
consumed field reads the real local; every returned scalar retains size kind.
-- @ref LLP 0002.003.001#8-the-s6-pilot — exact source LexOut returned value.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def visibleCountSource : Surface.Expr := .conditional (.binary .eq (.field "s" "nref") (.num .size 0)) (.field "s" "ntok") (.num .size 0)
def lexOutExpr : Surface.Expr := .record "LexOut" [("ntok",visibleCountSource,false),("nref",.field "s" "nref",false),("consumed",.var "consumed",true)]
def lexOutValue (state : LexState) (consumed : Nat) : Val :=
  .record [("ntok",Val.nat .size (Observation.visibleCount state)),("nref",Val.nat .size state.nref),("consumed",Val.nat .size consumed)]

theorem result_source_shape : S6.LexSpans.result = .result lexOutExpr := rfl

theorem visible_count_source (view : OutputView a c scope state count consumed) :
    ExprPath fullLayouts fullProgram visibleCountSource scope (Val.nat .size (Observation.visibleCount state)) scope := by
  have bound : state.nref<2^64 := by have := view.ir.2.2.2.1.2.1; omega
  have test := nat_eq (layouts := fullLayouts) (p := fullProgram)
    (ExprPath.field (state_read (field := "nref") view.fields (by rfl))) (ExprPath.num (k := .size) (n := 0) (by decide)) bound (by decide)
  apply ExprPath.conditional test
  by_cases clean : state.nref=0
  · simpa only [clean,beq_self_eq_true,ite_true,Observation.visibleCount] using
      (ExprPath.field (layouts := fullLayouts) (p := fullProgram) (state_read (field := "ntok") view.fields (by rfl)))
  · have ne : (state.nref==0)=false := by simpa using clean
    simpa only [ne,Bool.false_eq_true,ite_false,Observation.visibleCount,clean] using
      (ExprPath.num (layouts := fullLayouts) (p := fullProgram) (s := scope) (k := .size) (n := 0) (by decide))

theorem lex_out_source (view : OutputView a c scope state count consumed) :
    ExprPath fullLayouts fullProgram lexOutExpr scope (lexOutValue state consumed) scope := by
  have ntok := visible_count_source view
  have nref : ExprPath fullLayouts fullProgram (.field "s" "nref") scope (Val.nat .size state.nref) scope :=
    ExprPath.field (state_read (field := "nref") view.fields (by rfl))
  have used := ExprPath.var (layouts := fullLayouts) (p := fullProgram) view.consumedRead
  intro stack
  refine .next rfl (path_trans (ntok (.recordField "ntok" [] [("nref",.field "s" "nref",false),("consumed",.var "consumed",true)]::stack)) ?_)
  refine .next rfl (path_trans (nref (.recordField "nref" [("ntok",Val.nat .size (Observation.visibleCount state))] [("consumed",.var "consumed",true)]::stack)) ?_)
  refine .next rfl (path_trans (used (.recordField "consumed" [("ntok",Val.nat .size (Observation.visibleCount state)),("nref",Val.nat .size state.nref)] []::stack)) ?_)
  exact .next rfl .refl

theorem lex_out_return_values : Surface.returnValues (lexOutValue state consumed) =
    .ok [u64 (Observation.visibleCount state),u64 state.nref,u64 consumed] := rfl

theorem result_source_path (view : OutputView a c scope state count consumed) :
    BodyPath fullLayouts fullProgram [S6.LexSpans.result] scope (.returned (lexOutValue state consumed)) scope :=
  BodyPath.result (lex_out_source view)

#print axioms lex_out_source
end S6.LexSpans
