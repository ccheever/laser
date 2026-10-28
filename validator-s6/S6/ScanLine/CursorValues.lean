import S6.ScanLine.CursorScope
import S6.ScanLine.Syntax
import S6.ScanLine.Loop

/-!
[inferred] Cursor-only loops use the common source invariant and size rank.
-- @ref LLP 0002.003.001#8-the-s6-pilot — shared annotation/test/rank certificates.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {a : EntryInput} {s : Scope} {pos finish : Nat}

theorem cursor_test (header : CursorScope a s pos finish) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ExprPath fullLayouts fullProgram condition s (.bool (decide (pos < finish))) s := by
  apply ExprPath.nat_binary (op := .lt) (ExprPath.var header.cursor) (ExprPath.var header.limit) rfl rfl
    (by have := header.view.maxInput; change pos < 2^64; omega)
    (by have := header.view.maxInput; change finish < 2^64; omega)
  rfl

theorem cursor_invariants (header : CursorScope a s pos finish) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ClausesHold fullLayouts fullProgram invariants s := by
  intro clause member
  change clause ∈ [.binary .andThen (.binary .le (.var "i") (.var "end"))
    (.binary .le (.var "end") (.len "b"))] at member
  have equal := List.mem_singleton.mp member
  subst clause
  have hpos : pos < 2^64 := by have := header.view.maxInput; omega
  have hfinish : finish < 2^64 := by have := header.view.maxInput; omega
  have hlength : a.n+64 < 2^64 := by have := header.view.maxInput; omega
  have first := ExprPath.nat_binary (layouts := fullLayouts) (p := fullProgram) (op := .le)
    (ExprPath.var header.cursor) (ExprPath.var header.limit) rfl rfl hpos hfinish rfl
  have length : ExprPath fullLayouts fullProgram (.len "b") s (Val.nat .size (a.n+64)) s :=
    ExprPath.len header.view.read (by have := header.view.maxInput; change a.n+64 ≤ 9007199254740991; omega)
  have last := ExprPath.nat_binary (layouts := fullLayouts) (p := fullProgram) (op := .le)
    (ExprPath.var header.limit) length rfl rfl hfinish hlength rfl
  exact ExprPath.andThen (expr_result (other := .bool true) first (by simp [ordered]))
    (expr_result (other := .bool true) last (by simp [show finish ≤ a.n+64 by omega]))

theorem cursor_rank (header : CursorScope a s pos finish) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ExprPath fullLayouts fullProgram rank s (Val.nat .size (finish-pos)) s := by
  apply ExprPath.nat_binary (op := .sub) (ExprPath.var header.limit) (ExprPath.var header.cursor) rfl rfl
    (by have := header.view.maxInput; change finish < 2^64; omega)
    (by have := header.view.maxInput; change pos < 2^64; omega)
  simp only [ordered,↓reduceIte]

end S6.ScanLine
