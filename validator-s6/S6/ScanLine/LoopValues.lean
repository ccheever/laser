import S6.ScanLine.QuoteScope
import S6.ScanLine.Loop

/-!
[inferred] Every scan loop uses the same cursor invariant and size rank.
-- @ref LLP 0002.003.001#8-the-s6-pilot — shared annotation/test/rank certificates.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {a : EntryInput} {s : Scope} {pos finish : Nat} {flag : Bool}

theorem loop_test (header : QuoteScope a s pos finish flag) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ExprPath fullLayouts fullProgram condition s (.bool (decide (pos < finish))) s := by
  apply ExprPath.nat_binary (op := .lt) (ExprPath.var header.cursor) (ExprPath.var header.limit) rfl rfl
    (by have := header.view.maxInput; change pos < 2^64; omega)
    (by have := header.view.maxInput; change finish < 2^64; omega)
  rfl

theorem loop_invariants (header : QuoteScope a s pos finish flag) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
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

theorem loop_rank (header : QuoteScope a s pos finish flag) (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ExprPath fullLayouts fullProgram rank s (Val.nat .size (finish-pos)) s := by
  apply ExprPath.nat_binary (op := .sub) (ExprPath.var header.limit) (ExprPath.var header.cursor) rfl rfl
    (by have := header.view.maxInput; change finish < 2^64; omega)
    (by have := header.view.maxInput; change pos < 2^64; omega)
  simp only [ordered,↓reduceIte]

def sourcePrevious (previous : Option (List Nat)) : Option Int :=
  (previous.bind List.head?).map (fun n => (n : Int))

theorem source_previous_valid {previous : Option (List Nat)} {measure : Nat}
    (decrease : previous = none ∨ ∃ old, previous = some [old] ∧ measure < old) :
    (decide ((measure : Int) < 0) ||
      (sourcePrevious previous).any (fun old => (measure : Int) >= old)) = false := by
  rcases decrease with rfl | ⟨old,rfl,smaller⟩ <;> simp [sourcePrevious]
  all_goals omega

end S6.ScanLine
