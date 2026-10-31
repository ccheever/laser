import Lz4Spec.Spec

/-! [observed] General facts connecting the periodic match definition to the
byte recurrence, and excluding accidental cursor/progress restrictions. -/
namespace Lz4Spec

@[simp] theorem matchBytes_size (history : ByteArray) (offset length : Nat) :
    (matchBytes history offset length).size = length := by
  change (Array.ofFn (fun j : Fin length =>
    history[history.size - offset + j.val % offset]!)).size = length
  exact Array.size_ofFn

/-- [observed] A parse failure or the next literal-capacity check refuses any
history already larger than capacity, even when the next literal run is empty. -/
theorem sequences_overCapacity (input : ByteArray) (cap pos : Nat)
    (history : ByteArray) (lastMatch : Option Nat) (over : cap < history.size) :
    sequences input cap pos history lastMatch = none := by
  rw [sequences]
  cases hs : sequence input cap pos with
  | none => simp
  | some pair =>
    obtain ⟨s, next⟩ := pair
    have exceeds : history.size + s.literals.size > cap := by omega
    simp [exceeds]

/-- [observed] Omitting only the match-capacity check cannot enable success:
the recursive continuation with that oversized match still refuses. -/
theorem matchCapacityCheck_redundant (input : ByteArray) (cap next : Nat)
    (out : ByteArray) (offset length : Nat) (over : cap < out.size + length) :
    sequences input cap next (out ++ matchBytes out offset length) (some out.size) = none := by
  apply sequences_overCapacity
  simpa only [ByteArray.size_append, matchBytes_size] using over

theorem matchBytes_get (history : ByteArray) (offset length j : Nat) (hj : j < length) :
    (matchBytes history offset length)[j]'(by simpa) =
      history[history.size - offset + j % offset]! := by
  simp only [matchBytes, ByteArray.getElem_eq_getElem_data, Array.getElem_ofFn]

theorem expanded_match_get (history : ByteArray) (offset length j : Nat) (hj : j < length) :
    (history ++ matchBytes history offset length)[history.size + j]! =
      history[history.size - offset + j % offset]! := by
  have bound : history.size + j < (history ++ matchBytes history offset length).size := by
    simp only [ByteArray.size_append, matchBytes_size]
    omega
  rw [getElem!_pos (history ++ matchBytes history offset length) (history.size + j) bound,
    ByteArray.getElem_append_right (by omega)]
  simpa only [Nat.add_sub_cancel_left] using matchBytes_get history offset length j hj

/-- [observed] Each match byte equals the earlier output byte at distance
`offset`. The earlier byte may itself belong to this match. -/
theorem match_recurrence (history : ByteArray) (offset length j : Nat)
    (ho : 0 < offset) (hh : offset ≤ history.size) (hj : j < length) :
    let out := history ++ matchBytes history offset length
    out[history.size + j]! = out[history.size + j - offset]! := by
  dsimp
  rw [expanded_match_get history offset length j hj]
  by_cases hjo : j < offset
  · have index : history.size + j - offset = history.size - offset + j % offset := by
      rw [Nat.mod_eq_of_lt hjo]
      omega
    rw [index]
    have bound : history.size - offset + j % offset < history.size := by
      have := Nat.mod_lt j ho
      omega
    rw [getElem!_pos (history ++ matchBytes history offset length)
        (history.size - offset + j % offset)
        (by simp only [ByteArray.size_append, matchBytes_size]; omega),
      ByteArray.getElem_append_left bound, getElem!_pos history _ bound]
  · have index : history.size + j - offset = history.size + (j - offset) := by omega
    rw [index, expanded_match_get history offset length (j - offset) (by omega)]
    have rem : (j - offset) % offset = j % offset := by
      have eq : j = (j - offset) + offset := by omega
      conv => rhs; rw [eq]
      simp
    rw [rem]

theorem extension_bounds (input : ByteArray) (limit pos total len next : Nat)
    (h : extension input limit pos total = some (len, next)) :
    total ≤ len ∧ len ≤ limit ∧ pos < next ∧ next ≤ input.size := by
  induction pos, total using extension.induct input limit with
  | case1 pos total hp b over =>
    simp only [b] at over
    rw [extension] at h
    simp [hp, over] at h
  | case2 pos total hp b within continuation ih =>
    simp only [b] at within continuation ih
    rw [extension] at h
    simp only [dite_eq_left hp, ite_eq_right within, ite_eq_left continuation] at h
    obtain ⟨lower, upper, progress, endBound⟩ := ih h
    omega
  | case3 pos total hp b within terminal =>
    simp only [b] at within terminal
    rw [extension] at h
    simp only [dite_eq_left hp, ite_eq_right within, ite_eq_right terminal, Option.some.injEq,
      Prod.mk.injEq] at h
    obtain ⟨rfl, rfl⟩ := h
    omega
  | case4 pos total past =>
    rw [extension] at h
    simp [past] at h

theorem readLength_bounds (input : ByteArray) (limit nibble base pos len next : Nat)
    (h : readLength input limit nibble base pos = some (len, next)) :
    nibble + base ≤ len ∧ len ≤ limit ∧ pos ≤ next ∧ next ≤ max pos input.size := by
  unfold readLength at h
  split at h
  · contradiction
  · split at h
    · have bounds := extension_bounds input limit pos (nibble + base) len next h
      omega
    · simp only [Option.some.injEq, Prod.mk.injEq] at h
      obtain ⟨rfl, rfl⟩ := h
      omega

theorem sequence_progress (input : ByteArray) (cap pos next : Nat) (s : Sequence)
    (h : sequence input cap pos = some (s, next)) :
    pos < next ∧ next ≤ input.size := by
  unfold sequence at h
  split at h
  next hp =>
    cases hl : readLength input cap (input[pos].toNat / 16) 0 (pos + 1) with
    | none => simp [hl] at h
    | some pair =>
      obtain ⟨lit, p⟩ := pair
      have bounds := readLength_bounds input cap (input[pos].toNat / 16) 0 (pos + 1) lit p hl
      simp only [hl, bind, Option.bind] at h
      split at h
      · contradiction
      · split at h
        · simp only [Option.some.injEq, Prod.mk.injEq] at h
          omega
        · split at h
          next hq =>
            cases hm : readLength input cap (input[pos].toNat % 16) 4 (p + lit + 2) with
            | none => simp [hm] at h
            | some pair =>
              obtain ⟨len, q⟩ := pair
              have mb := readLength_bounds input cap (input[pos].toNat % 16) 4
                (p + lit + 2) len q hm
              simp only [hm, Option.some.injEq, Prod.mk.injEq] at h
              omega
          next => contradiction
  next => contradiction

end Lz4Spec
