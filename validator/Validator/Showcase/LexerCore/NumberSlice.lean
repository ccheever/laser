import Validator.Showcase.LexerCore.Contracts

/-!
[inferred] Decimal-loop interval facts assemble the exact `NumberSlice` required
by number_overflows. Optional fraction/sign cases retain their nonempty digits.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge numeric syntax at the real call boundary.
-/
namespace Validator.Showcase.FragmentV1.Lexer

 theorem slice_split (a : EntryInput) (m : Mem) (begin middle finish : Nat)
    (left : begin ≤ middle) (right : middle ≤ finish) :
    slice a m begin finish = slice a m begin middle ++ slice a m middle finish := by
  unfold slice
  rw [show finish-begin = (middle-begin)+(finish-middle) from by omega,
    List.range_add,List.map_append,List.map_map]
  congr 1
  apply List.map_congr_left
  intro j hj
  dsimp
  congr 1
  omega

 theorem slice_self (a : EntryInput) (m : Mem) (begin : Nat) : slice a m begin begin = [] := by
  simp [slice]

 theorem slice_one (a : EntryInput) (m : Mem) (begin : Nat) :
    slice a m begin (begin+1) = [byteAt a m begin] := by
  simp [slice,List.range_succ]

 theorem slice_nonempty (ordered : begin < finish) : slice a m begin finish ≠ [] := by
  intro empty
  have length := congrArg List.length empty
  simp only [slice,List.length_map,List.length_range,List.length_nil] at length
  omega

 theorem slice_all_digits (digits : ∀ j, begin ≤ j → j < finish → digitByte (byteAt a m j) = true) :
    ∀ d ∈ slice a m begin finish, digitByte d = true := by
  intro d hd
  obtain ⟨j,hj,rfl⟩ := List.mem_map.mp hd
  have range := List.mem_range.mp hj
  exact digits (begin+j) (by omega) (by omega)

/-- The whole/fraction loops establish `wholeDigits`/`fractionDigits`; the
exponent lookahead fixes `markerByte` and `sign`, then its loop establishes
`exponentDigits`. These conditions allow all decimal lengths admitted by n. -/
theorem number_slice_of_intervals (a : EntryInput) (m : Mem)
    (begin wholeEnd marker exponentBegin finish : Nat)
    (wholeNonempty : begin < wholeEnd) (wholeBeforeMarker : wholeEnd ≤ marker)
    (markerBeforeDigits : marker < exponentBegin) (exponentNonempty : exponentBegin < finish)
    (finishBound : finish ≤ a.n)
    (wholeDigits : ∀ j, begin ≤ j → j < wholeEnd → digitByte (byteAt a m j) = true)
    (fraction : wholeEnd = marker ∨
      wholeEnd+1 < marker ∧ byteAt a m wholeEnd = 46 ∧
        ∀ j, wholeEnd+1 ≤ j → j < marker → digitByte (byteAt a m j) = true)
    (markerByte : byteAt a m marker = 101 ∨ byteAt a m marker = 69)
    (sign : exponentBegin = marker+1 ∨
      exponentBegin = marker+2 ∧ (byteAt a m (marker+1) = 43 ∨ byteAt a m (marker+1) = 45))
    (exponentDigits : ∀ j, exponentBegin ≤ j → j < finish → digitByte (byteAt a m j) = true) :
    NumberSlice a m begin finish := by
  refine ⟨by omega,finishBound,
    slice a m begin wholeEnd, slice a m wholeEnd marker,
    slice a m marker (marker+1), slice a m (marker+1) exponentBegin,
    slice a m exponentBegin finish,
    slice_nonempty wholeNonempty, slice_all_digits wholeDigits, ?_, ?_, ?_,
    slice_nonempty exponentNonempty, slice_all_digits exponentDigits, ?_⟩
  · rcases fraction with same | ⟨room,point,digits⟩
    · left; rw [same,slice_self]
    · right
      refine ⟨slice a m (wholeEnd+1) marker,slice_nonempty room,?_,slice_all_digits digits⟩
      rw [slice_split a m wholeEnd (wholeEnd+1) marker (by omega) (by omega),slice_one,point]
      rfl
  · simpa [slice_one] using markerByte
  · rcases sign with same | ⟨same,plus | minus⟩
    · left; rw [same,slice_self]
    · right; left
      rw [same,show marker+2 = (marker+1)+1 from by omega,slice_one,plus]
    · right; right
      rw [same,show marker+2 = (marker+1)+1 from by omega,slice_one,minus]
  · rw [slice_split a m begin wholeEnd finish (by omega) (by omega),
      slice_split a m wholeEnd marker finish wholeBeforeMarker (by omega),
      slice_split a m marker (marker+1) finish (by omega) (by omega),
      slice_split a m (marker+1) exponentBegin finish (by omega) (by omega)]
    simp only [List.append_assoc]

#print axioms number_slice_of_intervals
end Validator.Showcase.FragmentV1.Lexer
