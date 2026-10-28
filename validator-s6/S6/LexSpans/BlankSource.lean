import S6.LexSpans.SpaceJoint
import S6.LexSpans.AtInline
import S6.LexSpans.SourceHeader
import Validator.Showcase.LexerCore.RootPhysical.BlankExec

/-!
[inferred] The source blank/comment discriminator uses short-circuit paths and
the supplied at joint on its actual argument Scope. A blank edge writes base
in the actual State record and continues the outer loop.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual blank/comment source routing.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def blankCondition : Surface.Expr := .binary .orElse (.binary .eq (.var "pos") (.var "end"))
  (.binary .andThen (.binary .eq (.index "b" (.var "pos")) (.num .u8 47))
    (.binary .eq (.call "at" [.var "b",.binary .add (.var "pos") (.num .size 1)]) (.num .u8 47)))
def blankBody : List Surface.Stmt := [.set (.field "s" "base") (.var "next"),.continueLoop]

theorem blank_test_source (helpers : Joint.HelpersReady) (view : RootView a c source current count)
    (header : SpaceSource a source pos finish tab) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ExprPath fullLayouts fullProgram blankCondition source
      (.bool (RootPhysical.Blank.flag a c.state.mem pos finish)) source := by
  have hn := header.view.maxInput
  have empty := nat_eq (layouts := fullLayouts) (p := fullProgram) (ExprPath.var header.cursorRead) (ExprPath.var header.limit)
    (by change pos < 2^64; omega) (by change finish < 2^64; omega)
  have slash := byte_index_eq header.view (ExprPath.var header.cursorRead) (by omega : pos < a.n+64)
    (by decide : 47 ≤ IntTy.u8.max) (by decide : 47 < 256)
  have next := size_add (layouts := fullLayouts) (p := fullProgram)
    (ExprPath.var (read_borrow_scalar (region := "b") header.cursorRead))
    (ExprPath.num (k := .size) (n := 1) (by decide)) (by change pos+1 ≤ 9007199254740991; omega)
  have lookahead := at_inline_call (callees_of_helpers helpers) a c source (pos+1) view.ir.2.1
    (RootPhysical.root_source view.ir.1) view.heap view.params.source (by omega) next
  have lookahead' : ExprPath fullLayouts fullProgram (.call "at" [.var "b",.binary .add (.var "pos") (.num .size 1)]) source
      (Val.nat .u8 (byteAt a source.context.heap.mem (pos+1))) source := by
    simpa only [show pos+1 < a.n+64 by omega,ite_true] using lookahead
  have second := nat_eq lookahead' (ExprPath.num (k := .u8) (n := 47) (by decide)) (BitVec.isLt _) (by decide : 47 < 256)
  have test := ExprPath.orElse empty (ExprPath.andThen slash second)
  have naturalEq : (pos == finish) = decide (pos = finish) := by
    apply Bool.eq_iff_iff.mpr
    simp only [beq_iff_eq,decide_eq_true_eq]
  have literal : (47 : Byte) = 47#8 := by decide
  simpa only [blankCondition,RootPhysical.Blank.flag,view.heap.1,byteAt,
    byte_beq_nat _ (by decide : 47 < 256),beq_iff_eq,literal,naturalEq] using test

theorem blank_body_source (view : RootView a c source current count)
    (nextRead : machineRead source.context source.loans "next" = .ok (Val.nat .size next)) :
    ScanLine.Prefix fullLayouts fullProgram blankBody source .continueLoop
      (putField source "s" "base" (Val.nat .size next)) := by
  apply state_set_path view.fields (by decide : "base" ∈ stateNames) view.writableState (ExprPath.var nextRead) |>.append
  intro suffix out final rest
  obtain ⟨rfl,rfl⟩ := rest
  exact BodyPath.continueLoop

end S6.LexSpans
