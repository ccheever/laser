import Validator.Showcase.LexerLeaf.Scanners.NumberSyntax

/-!
[inferred] The exponent-bearing grammar fixes the first marker and its optional sign.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — contract-valid numeric read positions.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

structure NumberShape (a : EntryInput) (m : Mem) (begin finish marker expStart : Nat) : Prop where
  begin_lt : begin < marker
  marker_lt : marker < finish
  exp_lt : expStart < finish
  marker_byte : byteAt a m marker = 101 ∨ byteAt a m marker = 69
  before_marker : ∀ j, begin ≤ j → j < marker → byteAt a m j ≠ 101 ∧ byteAt a m j ≠ 69
  exponent : ∀ j, expStart ≤ j → j < finish → digitByte (byteAt a m j) = true
  sign : (expStart = marker+1 ∧ byteAt a m (marker+1) ≠ 43 ∧ byteAt a m (marker+1) ≠ 45) ∨
    (expStart = marker+2 ∧ (byteAt a m (marker+1) = 43 ∨ byteAt a m (marker+1) = 45))

 theorem number_slice_shape (h : NumberSlice a m begin finish) :
    ∃ marker expStart, NumberShape a m begin finish marker expStart := by
  obtain ⟨hbegin,hfinish,whole,fraction,marker,sign,exponent,hwhole,hdigits,hfraction,hmarker,hsign,hexponent,hexpdigits,heq⟩ := h
  have hwl : 0 < whole.length := by cases whole <;> simp_all
  have hel : 0 < exponent.length := by cases exponent <;> simp_all
  have hml : marker.length = 1 := by rcases hmarker with rfl|rfl <;> rfl
  have length := congrArg List.length heq
  simp only [slice,List.length_map,List.length_range,List.length_append] at length
  let mark := begin+whole.length+fraction.length
  let exp := mark+marker.length+sign.length
  have markerShape : slice a m begin finish = (whole++fraction)++marker++(sign++exponent) := by
    simpa only [List.append_assoc] using heq
  have markerRead := number_component_lookup (a := a) (m := m) (begin := begin) (finish := finish) (index := 0)
    (whole++fraction) marker (sign++exponent) markerShape (by omega)
  refine ⟨mark,exp,⟨by dsimp [mark]; omega,by dsimp [mark]; omega,by dsimp [exp,mark]; omega,?_,?_,?_,?_⟩⟩
  · rcases hmarker with rfl|rfl
    · exact Or.inl (by simpa [mark,Nat.add_assoc] using markerRead.symm)
    · exact Or.inr (by simpa [mark,Nat.add_assoc] using markerRead.symm)
  · intro j hlo hhi
    have prefShape : slice a m begin finish = []++(whole++fraction)++(marker++sign++exponent) := by
      simpa only [List.nil_append,List.append_assoc] using heq
    have read := number_component_lookup (a := a) (m := m) (begin := begin) (finish := finish) (index := j-begin)
      [] (whole++fraction) (marker++sign++exponent) prefShape (by simp only [List.length_append]; dsimp [mark] at hhi; omega)
    have addr : begin+(([] : List Nat).length+(j-begin)) = j := by simp; omega
    rw [addr] at read
    have mem := List.mem_of_getElem? read
    rcases List.mem_append.mp mem with hw|hf
    · have hd := decimal_digit_bounds (hdigits _ hw); omega
    · rcases hfraction with rfl|⟨ds,_,rfl,hds⟩
      · simp at hf
      · rcases List.mem_cons.mp hf with he|hd
        · omega
        · have hd := decimal_digit_bounds (hds _ hd); omega
  · intro j hlo hhi
    have exponentShape : slice a m begin finish = (whole++fraction++marker++sign)++exponent++[] := by
      simpa only [List.append_assoc,List.append_nil] using heq
    have read := number_component_lookup (a := a) (m := m) (begin := begin) (finish := finish) (index := j-exp)
      (whole++fraction++marker++sign) exponent [] exponentShape (by dsimp [exp,mark] at *; omega)
    have address : begin+((whole++fraction++marker++sign).length+(j-exp)) = j := by
      simp only [List.length_append]; dsimp [exp,mark] at hlo ⊢; omega
    rw [address] at read
    exact hexpdigits _ (List.mem_of_getElem? read)
  · rcases hsign with rfl|rfl|rfl
    · left
      have expEq : exp = mark+1 := by dsimp [exp]; simp only [List.length_nil,hml] <;> omega
      refine ⟨expEq,?_,?_⟩
      all_goals
        have shape : slice a m begin finish = (whole++fraction++marker)++exponent++[] := by
          simpa only [List.append_nil,List.nil_append,List.append_assoc] using heq
        have read := number_component_lookup (a := a) (m := m) (begin := begin) (finish := finish) (index := 0)
          (whole++fraction++marker) exponent [] shape (by omega)
        have addr : begin+((whole++fraction++marker).length+0) = mark+1 := by
          simp only [List.length_append]; dsimp [mark]; omega
        rw [addr] at read
        have hd := decimal_digit_bounds (hexpdigits _ (List.mem_of_getElem? read))
        omega
    · right
      refine ⟨by dsimp [exp]; simp only [List.length_cons,List.length_nil,hml] <;> omega,Or.inl ?_⟩
      have read := number_component_lookup (a := a) (m := m) (begin := begin) (finish := finish) (index := 0)
        (whole++fraction++marker) [43] exponent (by simpa only [List.append_assoc] using heq) (by decide)
      have addr : begin+((whole++fraction++marker).length+0) = mark+1 := by
        simp only [List.length_append]; dsimp [mark]; omega
      simpa only [addr,List.getElem?_cons_zero,Option.some.injEq] using read.symm
    · right
      refine ⟨by dsimp [exp]; simp only [List.length_cons,List.length_nil,hml] <;> omega,Or.inr ?_⟩
      have read := number_component_lookup (a := a) (m := m) (begin := begin) (finish := finish) (index := 0)
        (whole++fraction++marker) [45] exponent (by simpa only [List.append_assoc] using heq) (by decide)
      have addr : begin+((whole++fraction++marker).length+0) = mark+1 := by
        simp only [List.length_append]; dsimp [mark]; omega
      simpa only [addr,List.getElem?_cons_zero,Option.some.injEq] using read.symm

#print axioms number_slice_shape
end Validator.Showcase.FragmentV1.Lexer.Scanners
