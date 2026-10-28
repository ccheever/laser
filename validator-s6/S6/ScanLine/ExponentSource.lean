import S6.ScanLine.SignSource
import S6.ScanLine.ExponentDigits

/-!
[inferred] Exponent control composes the sign, first-digit test and shared scan.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete source exponent prefix.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {a : EntryInput} {s : Scope} {pos finish : Nat}

def numberPrivate : List String := ["i","exponent","j"]

theorem exponent_source (header : CursorScope a s pos finish)
    (flag : machineRead s.context s.loans "exponent" = .ok (.bool false))
    (writeFlag : (s.readonly.contains "exponent" || s.loans.contains "exponent") = false)
    (ordered : pos ≤ finish) (bound : finish ≤ a.n) :
    ∃ final, Prefix fullLayouts fullProgram [exponentStmt] s .normal final ∧
      CursorScope a final (ScanDecimal.numberEnd a s.context.heap.mem pos finish) finish ∧
      LocalEffect numberPrivate s final ∧
      machineRead final.context final.loans "exponent" = .ok (.bool (ScanDecimal.exponentOK a s.context.heap.mem pos finish)) := by
  have hn := header.view.maxInput
  have test := exponent_test header ordered bound
  by_cases positive : ScanDecimal.markerOK a s.context.heap.mem pos finish = true
  · have inside : pos < finish := of_decide_eq_true (ScanDecimal.and_true positive).1
    let initial := bind s "j" true (Val.nat .size (pos+1))
    have firstHeader : CursorScope a initial pos finish :=
      header.bind_aux (by decide) (by decide) (by decide) (by decide) (by decide) (by decide)
    have jAvailable : s.loans.contains "j" = false := header.locals "j" (by decide)
    have firstRead : machineRead initial.context initial.loans "j" = .ok (Val.nat .size (pos+1)) := read_bind_scalar jAvailable
    have firstWrite : (initial.readonly.contains "j" || initial.loans.contains "j") = false := writable_bind_mutable jAvailable
    obtain ⟨signed,signPath,signedHeader,signEffect,jRead,_⟩ := sign_source firstHeader firstRead firstWrite (by omega) bound
    have signedHeap : signed.context.heap = s.context.heap := signEffect.heap
    let first := ScanDecimal.exponentBegin a s.context.heap.mem pos finish
    have jRead' : machineRead signed.context signed.loans "j" = .ok (Val.nat .size first) := by
      simpa only [initial,bind_heap,signedIndex,first,ScanDecimal.exponentBegin] using jRead
    have firstBound : first ≤ finish+1 := by
      dsimp only [first,ScanDecimal.exponentBegin]
      split <;> omega
    have initialFlag : machineRead initial.context initial.loans "exponent" = .ok (.bool false) :=
      (read_bind_other (by decide)).trans flag
    have signedFlag := (signEffect.machineRead (by simp : "exponent" ∉ ["j"])).trans initialFlag
    have initialWritable : (initial.readonly.contains "exponent" || initial.loans.contains "exponent") = false :=
      writable_bind_other writeFlag (by decide)
    have signedWritable := signEffect.allowed (by simp) initialWritable
    obtain ⟨final,digitsPath,finalHeader,digitsEffect,finalFlag⟩ :=
      exponent_digits_source signedHeader signedFlag signedWritable jRead' firstBound bound
    have plus : ExprPath fullLayouts fullProgram (.binary .add (.var "i") (.num .size 1)) s
        (Val.nat .size (pos+1)) s :=
      size_add (ExprPath.var header.cursor) (ExprPath.num (by decide))
        (by change pos+1 ≤ 9007199254740991; omega)
    have body : Prefix fullLayouts fullProgram exponentBody s .normal final := by
      rw [exponent_body_shape]
      exact Prefix.letMut plus (signPath.append digitsPath)
    have initEffect : LocalEffect numberPrivate s initial := LocalEffect.bind (by simp [numberPrivate])
    have signPrivate : LocalEffect numberPrivate initial signed := signEffect.widen (by
      intro name member
      simp only [List.mem_singleton] at member
      subst name
      simp [numberPrivate])
    have digitsPrivate : LocalEffect numberPrivate signed final := digitsEffect.widen (by
      intro name member
      exact List.mem_append_left ["j"] member)
    refine ⟨final,?_,?_,(initEffect.trans signPrivate).trans digitsPrivate,?_⟩
    · rw [exponent_shape]
      exact Prefix.branch (expr_result (other := .bool true) test (congrArg Val.bool positive)) body
    · simpa only [exponentCursor,exponentAdmit,signedHeap,ScanDecimal.numberEnd,
        ScanDecimal.exponentOK,positive,Bool.true_and,first] using finalHeader
    · simpa only [exponentAdmit,signedHeap,ScanDecimal.exponentOK,positive,Bool.true_and,first] using finalFlag
  · have negative := Bool.eq_false_iff.mpr positive
    refine ⟨s,?_,?_,LocalEffect.refl,?_⟩
    · rw [exponent_shape]
      exact Prefix.branch (expr_result (other := .bool false) test (congrArg Val.bool negative)) Prefix.nil
    · simpa only [ScanDecimal.numberEnd,ScanDecimal.exponentOK,negative,Bool.false_and,
        Bool.false_eq_true,↓reduceIte] using header
    · simpa only [ScanDecimal.exponentOK,negative,Bool.false_and] using flag

#print axioms exponent_source
end S6.ScanLine
