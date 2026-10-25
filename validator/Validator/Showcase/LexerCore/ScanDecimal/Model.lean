import Validator.Showcase.LexerCore.ScanDecimal.Endpoint
import Validator.Showcase.LexerCore.NumberSlice

/-!
[inferred] Interval witnesses for the scanned decimal syntax. These mathematical
endpoints are identified with the real locals by checked execution certificates.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — establish NumberSlice before the overflow call.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanDecimal
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

theorem and_true {x y : Bool} (h : (x && y) = true) : x = true ∧ y = true := by
  simpa only [Bool.and_eq_true] using h

def fractionOK (a : EntryInput) (m : Mem) (point finish : Nat) : Bool :=
  decide (point+1 < finish) && (byteAt a m point == 46) && digitByte (byteAt a m (point+1))

def fractionEnd (a : EntryInput) (m : Mem) (point finish : Nat) : Nat :=
  if fractionOK a m point finish then endpoint a m (point+1) finish else point

def markerOK (a : EntryInput) (m : Mem) (marker finish : Nat) : Bool :=
  decide (marker < finish) && (byteAt a m marker == 101 || byteAt a m marker == 69)

def signOK (a : EntryInput) (m : Mem) (pos finish : Nat) : Bool :=
  decide (pos < finish) && (byteAt a m pos == 43 || byteAt a m pos == 45)

def exponentBegin (a : EntryInput) (m : Mem) (marker finish : Nat) : Nat :=
  marker+1+(if signOK a m (marker+1) finish then 1 else 0)

def exponentOK (a : EntryInput) (m : Mem) (marker finish : Nat) : Bool :=
  markerOK a m marker finish && decide (exponentBegin a m marker finish < finish) &&
    digitByte (byteAt a m (exponentBegin a m marker finish))

def numberEnd (a : EntryInput) (m : Mem) (marker finish : Nat) : Nat :=
  if exponentOK a m marker finish then endpoint a m (exponentBegin a m marker finish+1) finish else marker

 theorem fraction_bounds (a : EntryInput) (m : Mem) (point finish : Nat) (hp : point ≤ finish) :
    point ≤ fractionEnd a m point finish ∧ fractionEnd a m point finish ≤ finish := by
  unfold fractionEnd
  split
  · next h =>
    have bound : point+1 < finish := (and_true (and_true h).1).1 |> of_decide_eq_true
    have spec := endpoint_spec a m (point+1) finish (by omega)
    omega
  · exact ⟨Nat.le_refl _,hp⟩

 theorem number_bounds (a : EntryInput) (m : Mem) (marker finish : Nat) (hm : marker ≤ finish) :
    marker ≤ numberEnd a m marker finish ∧ numberEnd a m marker finish ≤ finish := by
  unfold numberEnd
  split
  · next h =>
    have bound : exponentBegin a m marker finish < finish :=
      of_decide_eq_true ((and_true (and_true h).1).2)
    have spec := endpoint_spec a m (exponentBegin a m marker finish+1) finish (by omega)
    have beginBound : marker < exponentBegin a m marker finish := by
      unfold exponentBegin; split <;> omega
    omega
  · exact ⟨Nat.le_refl _,hm⟩

 theorem scanned_number_slice (a : EntryInput) (m : Mem) (begin finish : Nat)
    (inside : begin < finish) (hf : finish ≤ a.n) (digit : digitByte (byteAt a m begin) = true)
    (accepted : exponentOK a m (fractionEnd a m (endpoint a m begin finish) finish) finish = true) :
    NumberSlice a m begin
      (numberEnd a m (fractionEnd a m (endpoint a m begin finish) finish) finish) := by
  let wholeEnd := endpoint a m begin finish
  let marker := fractionEnd a m wholeEnd finish
  let first := exponentBegin a m marker finish
  have wholeSpec := endpoint_spec a m begin finish (by omega)
  have wholeProgress := endpoint_progress a m begin finish inside digit
  have fracBounds := fraction_bounds a m wholeEnd finish wholeSpec.2.1
  have accept : exponentOK a m marker finish = true := accepted
  have parts := and_true accept
  have before := and_true parts.1
  have markerParts := and_true before.1
  have markerInside : marker < finish := of_decide_eq_true markerParts.1
  have markerByte : byteAt a m marker = 101 ∨ byteAt a m marker = 69 := by
    simpa only [Bool.or_eq_true,beq_iff_eq] using markerParts.2
  have firstInside : first < finish := of_decide_eq_true before.2
  have firstDigit : digitByte (byteAt a m first) = true := parts.2
  have expSpec := endpoint_spec a m (first+1) finish (by omega)
  have expDigits : ∀ j, first ≤ j → j < endpoint a m (first+1) finish → digitByte (byteAt a m j) = true := by
    intro j lower upper
    by_cases same : j = first
    · simpa only [same] using firstDigit
    · exact expSpec.2.2.2 j (by omega) upper
  have fraction : wholeEnd = marker ∨ wholeEnd+1 < marker ∧ byteAt a m wholeEnd = 46 ∧
      ∀ j, wholeEnd+1 ≤ j → j < marker → digitByte (byteAt a m j) = true := by
    by_cases point : fractionOK a m wholeEnd finish = true
    · have pointParts := and_true point
      have firstParts := and_true pointParts.1
      have nextInside : wholeEnd+1 < finish := of_decide_eq_true firstParts.1
      have nextDigit := pointParts.2
      have nextProgress := endpoint_progress a m (wholeEnd+1) finish nextInside nextDigit
      have nextSpec := endpoint_spec a m (wholeEnd+1) finish (by omega)
      have markerEq : marker = endpoint a m (wholeEnd+1) finish := by simp [marker,fractionEnd,point]
      refine Or.inr ⟨by omega,?_,?_⟩
      · exact of_decide_eq_true (by simpa using firstParts.2)
      · simpa only [markerEq] using nextSpec.2.2.2
    · left; simp [marker,fractionEnd,point]
  have sign : first = marker+1 ∨ first = marker+2 ∧
      (byteAt a m (marker+1) = 43 ∨ byteAt a m (marker+1) = 45) := by
    by_cases signed : signOK a m (marker+1) finish = true
    · right
      refine ⟨by simp [first,exponentBegin,signed],?_⟩
      have ps := (and_true signed).2
      simpa only [Bool.or_eq_true,beq_iff_eq] using ps
    · left; simp [first,exponentBegin,signed]
  have result := number_slice_of_intervals a m begin wholeEnd marker first (endpoint a m (first+1) finish)
    wholeProgress fracBounds.1 (by unfold first exponentBegin; split <;> omega)
    (by omega) (by omega) wholeSpec.2.2.2 fraction markerByte sign expDigits
  change NumberSlice a m begin (numberEnd a m marker finish)
  simpa only [numberEnd,accept,↓reduceIte,first] using result

#print axioms scanned_number_slice
end Validator.Showcase.FragmentV1.Lexer.ScanDecimal
