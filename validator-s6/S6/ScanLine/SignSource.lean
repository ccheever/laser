import S6.ScanLine.NumberValues
import S6.ScanLine.LocalEffect

/-!
[inferred] The optional exponent sign uses one branch and one checked increment.
-- @ref LLP 0002.003.001#8-the-s6-pilot — local source exponent control.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {a : EntryInput} {s : Scope} {pos finish j : Nat}

def signedIndex (a : EntryInput) (memory : Mem) (j finish : Nat) : Nat :=
  j + if ScanDecimal.signOK a memory j finish then 1 else 0

theorem sign_source (header : CursorScope a s pos finish)
    (read : machineRead s.context s.loans "j" = .ok (Val.nat .size j))
    (allowed : (s.readonly.contains "j" || s.loans.contains "j") = false)
    (jbound : j ≤ finish+1) (bound : finish ≤ a.n) :
    ∃ final, Prefix fullLayouts fullProgram [signStmt] s .normal final ∧
      CursorScope a final pos finish ∧ LocalEffect ["j"] s final ∧
      machineRead final.context final.loans "j" = .ok (Val.nat .size (signedIndex a s.context.heap.mem j finish)) ∧
      (final.readonly.contains "j" || final.loans.contains "j") = false := by
  have hn := header.view.maxInput
  have test := sign_test header read jbound bound
  by_cases positive : ScanDecimal.signOK a s.context.heap.mem j finish = true
  · have inside : j < finish := of_decide_eq_true (ScanDecimal.and_true positive).1
    let final := put s "j" (Val.nat .size (j+1))
    have body : Prefix fullLayouts fullProgram [.addAssign (.local "j") (.num .size 1)] s .normal final :=
      add_local_size read allowed (by change j+1 ≤ 9007199254740991; omega) (by decide) Prefix.nil
    refine ⟨final,?_,header.put_aux (by decide) (by decide) (by decide),LocalEffect.put (by simp),?_,allowed⟩
    · rw [sign_shape]
      exact Prefix.branch (expr_result (other := .bool true) test (by rw [positive])) body
    · have updated : machineRead final.context final.loans "j" = .ok (Val.nat .size (j+1)) :=
        read_put_scalar (Bool.or_eq_false_iff.mp allowed).2
      simpa only [signedIndex,positive,↓reduceIte] using updated
  · have negative := Bool.eq_false_iff.mpr positive
    refine ⟨s,?_,header,LocalEffect.refl,?_,allowed⟩
    · rw [sign_shape]
      exact Prefix.branch (expr_result (other := .bool false) test (by rw [negative])) Prefix.nil
    · simpa only [signedIndex,negative,Bool.false_eq_true,↓reduceIte,Nat.add_zero] using read

#print axioms sign_source
end S6.ScanLine
