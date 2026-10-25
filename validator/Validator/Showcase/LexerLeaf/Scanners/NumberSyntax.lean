import Validator.Showcase.LexerLeaf.Scanners.NumberBounds

/-!
[inferred] Decimal-list syntax supplies concrete marker and exponent read positions.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — grammar-derived numeric cursor bounds.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
variable {a : EntryInput} {m : Mem} {begin finish index : Nat}

theorem number_slice_lookup (bound : index < finish-begin) :
    (slice a m begin finish)[index]? = some (byteAt a m (begin+index)) := by
  simp only [slice,List.getElem?_map,List.getElem?_range bound,Option.map_some]

theorem number_component_lookup (leading component suffix : List Nat)
    (shape : slice a m begin finish = leading ++ component ++ suffix) (bound : index < component.length) :
    component[index]? = some (byteAt a m (begin+(leading.length+index))) := by
  have length := congrArg List.length shape
  simp only [slice,List.length_map,List.length_range,List.length_append] at length
  have read := number_slice_lookup (a := a) (m := m) (begin := begin) (finish := finish) (index := leading.length+index) (by omega)
  have shape' : slice a m begin finish = leading ++ (component ++ suffix) := by simpa only [List.append_assoc] using shape
  rw [shape',List.getElem?_append_right (by omega)] at read
  simp only [Nat.add_sub_cancel_left] at read
  rw [List.getElem?_append_left bound] at read
  exact read

theorem number_slice_positions (h : NumberSlice a m begin finish) :
    ∃ marker exponentStart, begin < marker ∧ marker < exponentStart ∧ exponentStart < finish ∧
      (byteAt a m marker = 101 ∨ byteAt a m marker = 69) ∧
      (∀ j, exponentStart ≤ j → j < finish → digitByte (byteAt a m j) = true) := by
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
  have markerByte : byteAt a m mark = 101 ∨ byteAt a m mark = 69 := by
    rcases hmarker with hmarker|hmarker
    · subst marker
      exact Or.inl (by simpa [mark,Nat.add_assoc] using markerRead.symm)
    · subst marker
      exact Or.inr (by simpa [mark,Nat.add_assoc] using markerRead.symm)
  refine ⟨mark,exp,by dsimp [mark]; omega,by dsimp [exp]; omega,by dsimp [exp,mark]; omega,markerByte,?_⟩
  intro j hlo hhi
  have exponentShape : slice a m begin finish = (whole++fraction++marker++sign)++exponent++[] := by
    simpa only [List.append_assoc,List.append_nil] using heq
  have read := number_component_lookup (a := a) (m := m) (begin := begin) (finish := finish) (index := j-exp)
    (whole++fraction++marker++sign) exponent [] exponentShape (by dsimp [exp,mark] at *; omega)
  have address : begin+((whole++fraction++marker++sign).length+(j-exp)) = j := by
    simp only [List.length_append]
    dsimp [exp,mark] at hlo ⊢
    omega
  rw [address] at read
  exact hexpdigits _ (List.mem_of_getElem? read)

#print axioms number_slice_positions
end Validator.Showcase.FragmentV1.Lexer.Scanners
