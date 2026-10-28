import S6.ScanLine.NumberValues
import S6.ScanLine.LocalEffect

/-!
[inferred] Accepted exponent digits compose two assignments and the shared loop.
-- @ref LLP 0002.003.001#8-the-s6-pilot — source exponent acceptance without branch histories.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {a : EntryInput} {s : Scope} {pos finish j : Nat}

def exponentAdmit (a : EntryInput) (memory : Mem) (j finish : Nat) : Bool :=
  decide (j < finish) && digitByte (byteAt a memory j)
def exponentCursor (a : EntryInput) (memory : Mem) (pos j finish : Nat) : Nat :=
  if exponentAdmit a memory j finish then ScanDecimal.endpoint a memory (j+1) finish else pos

theorem exponent_digits_source (header : CursorScope a s pos finish)
    (flag : machineRead s.context s.loans "exponent" = .ok (.bool false))
    (writeFlag : (s.readonly.contains "exponent" || s.loans.contains "exponent") = false)
    (readJ : machineRead s.context s.loans "j" = .ok (Val.nat .size j))
    (jbound : j ≤ finish+1) (bound : finish ≤ a.n) :
    ∃ final, Prefix fullLayouts fullProgram [exponentDigitsStmt] s .normal final ∧
      CursorScope a final (exponentCursor a s.context.heap.mem pos j finish) finish ∧
      LocalEffect ["i","exponent"] s final ∧
      machineRead final.context final.loans "exponent" = .ok (.bool (exponentAdmit a s.context.heap.mem j finish)) := by
  have hn := header.view.maxInput
  have test := exponent_digits_test header readJ jbound bound
  by_cases positive : exponentAdmit a s.context.heap.mem j finish = true
  · have inside : j < finish := of_decide_eq_true (ScanDecimal.and_true positive).1
    let flagScope := put s "exponent" (.bool true)
    let loopScope := put flagScope "i" (Val.nat .size (j+1))
    have flagHeader : CursorScope a flagScope pos finish := header.put_aux (by decide) (by decide) (by decide)
    have loopHeader : CursorScope a loopScope (j+1) finish := flagHeader.put_cursor _
    obtain ⟨final,loop,after_,effect,_,_⟩ := digit_loop_source loopHeader (by omega) bound
    have plus : ExprPath fullLayouts fullProgram (.binary .add (.var "j") (.num .size 1)) flagScope
        (Val.nat .size (j+1)) flagScope :=
      size_add (ExprPath.var ((read_put_other (by decide)).trans readJ)) (ExprPath.num (by decide))
        (by change j+1 ≤ 9007199254740991; omega)
    have body : Prefix fullLayouts fullProgram
        [.set (.local "exponent") (.boolean true),.set (.local "i") (.binary .add (.var "j") (.num .size 1)),digitLoop]
        s .normal final :=
      Prefix.setLocal writeFlag ExprPath.boolean (Prefix.setLocal flagHeader.writeCursor plus loop)
    have setFlag : LocalEffect ["i","exponent"] s flagScope := LocalEffect.put (by simp)
    have setCursor : LocalEffect ["i","exponent"] flagScope loopScope := LocalEffect.put (by simp)
    have wholeEffect := (setFlag.trans setCursor).trans (effect.widen (fun _ hn => List.mem_append_left _ hn))
    have readFlag : machineRead loopScope.context loopScope.loans "exponent" = .ok (.bool true) :=
      (read_put_other (by decide)).trans (read_put_bool (Bool.or_eq_false_iff.mp writeFlag).2)
    refine ⟨final,?_,?_,wholeEffect,?_⟩
    · rw [exponent_digits_shape]
      exact Prefix.branch (expr_result (other := .bool true) test (by exact congrArg Val.bool positive)) body
    · simpa only [exponentCursor,positive,↓reduceIte,loopScope,flagScope,put_heap] using after_
    · simpa only [positive] using (effect.machineRead (by simp : "exponent" ∉ ["i"])).trans readFlag
  · have negative := Bool.eq_false_iff.mpr positive
    refine ⟨s,?_,?_,LocalEffect.refl,?_⟩
    · rw [exponent_digits_shape]
      exact Prefix.branch (expr_result (other := .bool false) test (congrArg Val.bool negative)) Prefix.nil
    · simpa only [exponentCursor,negative,Bool.false_eq_true,↓reduceIte] using header
    · simpa only [negative] using flag

#print axioms exponent_digits_source
end S6.ScanLine
