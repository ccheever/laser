import S6.ScanLine.CursorScope

/-!
[inferred] Shared checked scalar and padded-lookahead expressions.
-- @ref LLP 0002.003.001#8-the-s6-pilot — reuse construct rules for numeric routing.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
variable {layouts : List Layout} {p : Surface.Program} {s : Scope}

theorem size_add (left : ExprPath layouts p lhs s (Val.nat .size x) s)
    (right : ExprPath layouts p rhs s (Val.nat .size y) s) (bound : x+y ≤ IntTy.size.max) :
    ExprPath layouts p (.binary .add lhs rhs) s (Val.nat .size (x+y)) s := by
  apply ExprPath.nat_binary left right rfl rfl (by change x < 2^64; change x+y ≤ 9007199254740991 at bound; omega)
    (by change y < 2^64; change x+y ≤ 9007199254740991 at bound; omega)
  simp only [bound,↓reduceIte]

theorem size_sub (left : ExprPath layouts p lhs s (Val.nat .size x) s)
    (right : ExprPath layouts p rhs s (Val.nat .size y) s) (bound : x ≤ IntTy.size.max) (ordered : y ≤ x) :
    ExprPath layouts p (.binary .sub lhs rhs) s (Val.nat .size (x-y)) s := by
  apply ExprPath.nat_binary left right rfl rfl (by change x < 2^64; change x ≤ 9007199254740991 at bound; omega)
    (by change y < 2^64; change x ≤ 9007199254740991 at bound; omega)
  simp only [ordered,↓reduceIte]

theorem size_lt (left : ExprPath layouts p lhs s (Val.nat .size x) s)
    (right : ExprPath layouts p rhs s (Val.nat .size y) s)
    (hx : x < 2^64) (hy : y < 2^64) :
    ExprPath layouts p (.binary .lt lhs rhs) s (.bool (decide (x < y))) s :=
  ExprPath.nat_binary left right rfl rfl hx hy rfl

theorem byte_index_eq (view : SourceView a s)
    (index : ExprPath fullLayouts fullProgram indexExpr s (Val.nat .size n) s)
    (bound : n < a.n+64) (literal : k ≤ IntTy.u8.max) (small : k < 256) :
    ExprPath fullLayouts fullProgram (.binary .eq (.index "b" indexExpr) (.num .u8 k)) s
      (.bool (byteAt a s.context.heap.mem n == k)) s :=
  nat_eq (view.index _ index bound) (ExprPath.num literal) (BitVec.isLt _) small

theorem digit_index (view : SourceView a s)
    (index : ExprPath fullLayouts fullProgram indexExpr s (Val.nat .size n) s)
    (bound : n < a.n+64) :
    ExprPath fullLayouts fullProgram (.call "digit" [.index "b" indexExpr]) s
      (.bool (digitByte (byteAt a s.context.heap.mem n))) s := by
  exact digit_call_path rfl (BitVec.isLt _) (view.index _ index bound)

end S6.ScanLine
