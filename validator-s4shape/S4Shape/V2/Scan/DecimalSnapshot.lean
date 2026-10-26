import S4Shape.V2.Scan.DecimalNumber

/-!
[inferred] The frozen decimal model reads only the consumed source and padding.
Its equality follows from the existing public source-byte relation.
-- @ref LLP 0002.003#118-s4-the-route — identify literal/frozen numeric endpoints using bounded source agreement.
-/
namespace S4Shape.V2.ScanProgress.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open ScanDecimal
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

variable {af av : EntryInput} {m n : Mem} {finish : Nat}

def BytesThrough (af av : EntryInput) (m n : Mem) (finish : Nat) : Prop :=
  ∀ i, i ≤ finish+3 → byteAt af m i = byteAt av n i

theorem scan_digits_congr (bytes : BytesThrough af av m n finish) (remaining cursor : Nat)
    (bound : cursor+remaining ≤ finish) : scanDigits af m cursor remaining = scanDigits av n cursor remaining := by
  induction remaining generalizing cursor with
  | zero => rfl
  | succ remaining ih =>
    simp only [scanDigits,bytes cursor (by omega)]
    split
    · exact ih (cursor+1) (by omega)
    · rfl

theorem endpoint_congr (bytes : BytesThrough af av m n finish) (start : Nat) (bound : start ≤ finish) :
    endpoint af m start finish = endpoint av n start finish := by
  exact scan_digits_congr bytes (finish-start) start (by omega)

theorem fraction_ok_congr (bytes : BytesThrough af av m n finish) (point : Nat) (bound : point ≤ finish) :
    fractionOK af m point finish = fractionOK av n point finish := by
  simp only [fractionOK,bytes point (by omega),bytes (point+1) (by omega)]

theorem fraction_end_congr (bytes : BytesThrough af av m n finish) (point : Nat) (bound : point ≤ finish) :
    fractionEnd af m point finish = fractionEnd av n point finish := by
  have eq := fraction_ok_congr bytes point bound
  unfold fractionEnd
  rw [←eq]
  split
  · rename_i accepted
    have inside : point+1 < finish := of_decide_eq_true ((and_true (and_true accepted).1).1)
    exact endpoint_congr bytes (point+1) (by omega)
  · rfl

theorem exponent_begin_congr (bytes : BytesThrough af av m n finish) (marker : Nat) (bound : marker ≤ finish) :
    exponentBegin af m marker finish = exponentBegin av n marker finish := by
  simp only [exponentBegin,signOK,bytes (marker+1) (by omega)]

theorem exponent_ok_congr (bytes : BytesThrough af av m n finish) (marker : Nat) (bound : marker ≤ finish) :
    exponentOK af m marker finish = exponentOK av n marker finish := by
  have first := exponent_begin_congr bytes marker bound
  have upper : exponentBegin af m marker finish ≤ finish+2 := by
    unfold exponentBegin
    split <;> omega
  simp only [exponentOK,markerOK,bytes marker (by omega),←first,
    bytes (exponentBegin af m marker finish) (by omega)]

theorem number_end_congr (bytes : BytesThrough af av m n finish) (marker : Nat) (bound : marker ≤ finish) :
    numberEnd af m marker finish = numberEnd av n marker finish := by
  have eq := exponent_ok_congr bytes marker bound
  have first := exponent_begin_congr bytes marker bound
  unfold numberEnd
  rw [←eq,←first]
  split
  · rename_i accepted
    have inside : exponentBegin af m marker finish < finish :=
      of_decide_eq_true ((and_true (and_true accepted).1).2)
    exact endpoint_congr bytes (exponentBegin af m marker finish+1) (by omega)
  · rfl

theorem numeric_snapshot_congr (bytes : BytesThrough af av m n finish) (begin : Nat) (bound : begin ≤ finish) :
    numericEnd af m begin finish = numericEnd av n begin finish ∧
    numericExponent af m begin finish = numericExponent av n begin finish := by
  have whole := endpoint_congr bytes begin bound
  have wholeBounds := endpoint_spec af m begin finish bound
  have frac := fraction_end_congr bytes (endpoint af m begin finish) wholeBounds.2.1
  have marker : numericMarker af m begin finish = numericMarker av n begin finish := by
    simpa only [numericMarker,←whole] using frac
  have markerBounds := fraction_bounds af m (endpoint af m begin finish) finish wholeBounds.2.1
  constructor
  · simpa only [numericEnd,←marker] using number_end_congr bytes (numericMarker af m begin finish) markerBounds.2
  · simpa only [numericExponent,←marker] using exponent_ok_congr bytes (numericMarker af m begin finish) markerBounds.2

#print axioms numeric_snapshot_congr
end S4Shape.V2.ScanProgress.Decimal
