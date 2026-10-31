import Lz4Spec.Boundaries

/-! [observed] An accepted match block whose decoded length reaches the
capacity limit exactly; all large arrays stay symbolic during checking. -/
namespace Lz4Spec

def longMatchLength (k r : Nat) : Nat := 19 + 255 * k + r

def longMatchBlock (k r : Nat) : ByteArray :=
  ⟨Array.ofFn fun i : Fin (k + 11) =>
    if i.val = 0 then 0x1f else if i.val = 1 then 120
    else if i.val = 2 then 1 else if i.val = 3 then 0
    else if i.val < k + 4 then 255 else if i.val = k + 4 then UInt8.ofNat r
    else if i.val = k + 5 then 0x50 else UInt8.ofNat (97 + (i.val - (k + 6)))⟩

def longMatchHead (k r : Nat) : ByteArray := (longMatchBlock k r).extract 1 2
def longMatchTail (k r : Nat) : ByteArray := (longMatchBlock k r).extract (k + 6) (k + 11)
def longMatchOutput (k r : Nat) : ByteArray :=
  longMatchHead k r ++ matchBytes (longMatchHead k r) 1 (longMatchLength k r) ++ longMatchTail k r

@[simp] theorem longMatchBlock_size (k r : Nat) : (longMatchBlock k r).size = k + 11 := by
  change (Array.ofFn _).size = _
  exact Array.size_ofFn

@[simp] theorem longMatchHead_size (k r : Nat) : (longMatchHead k r).size = 1 := by
  simp only [longMatchHead, ByteArray.size_extract, longMatchBlock_size]
  omega

@[simp] theorem longMatchTail_size (k r : Nat) : (longMatchTail k r).size = 5 := by
  simp only [longMatchTail, ByteArray.size_extract, longMatchBlock_size, Nat.min_self]
  omega

@[simp] theorem longMatchOutput_size (k r : Nat) :
    (longMatchOutput k r).size = 25 + 255 * k + r := by
  simp only [longMatchOutput, ByteArray.size_append, longMatchHead_size,
    matchBytes_size, longMatchTail_size, longMatchLength]
  omega

theorem longMatchBlock_get (k r i : Nat) (hi : i < (longMatchBlock k r).size) :
    (longMatchBlock k r)[i]'hi =
      if i = 0 then 0x1f else if i = 1 then 120 else if i = 2 then 1
      else if i = 3 then 0 else if i < k + 4 then 255
      else if i = k + 4 then UInt8.ofNat r else if i = k + 5 then 0x50
      else UInt8.ofNat (97 + (i - (k + 6))) := by
  simp only [longMatchBlock, ByteArray.getElem_eq_getElem_data, Array.getElem_ofFn]

theorem longMatchBlock_extension (k r cap : Nat) (hr : r < 255)
    (hc : longMatchLength k r ≤ cap) :
    extension (longMatchBlock k r) cap 4 19 = some (longMatchLength k r, k + 5) := by
  have h := extension_run (longMatchBlock k r) cap 4 19 k r hr
    (by simp only [longMatchBlock_size]; omega) hc
    (by
      intro j hj
      have hi : 4 + j < (longMatchBlock k r).size := by simp only [longMatchBlock_size]; omega
      rw [getElem!_pos (longMatchBlock k r) (4 + j) hi, longMatchBlock_get]
      simp only [ite_eq_right (by omega : 4 + j ≠ 0), ite_eq_right (by omega : 4 + j ≠ 1),
        ite_eq_right (by omega : 4 + j ≠ 2), ite_eq_right (by omega : 4 + j ≠ 3),
        ite_eq_left (by omega : 4 + j < k + 4)])
    (by
      have hi : 4 + k < (longMatchBlock k r).size := by simp only [longMatchBlock_size]; omega
      rw [getElem!_pos (longMatchBlock k r) (4 + k) hi, longMatchBlock_get]
      simp only [ite_eq_right (by omega : 4 + k ≠ 0), ite_eq_right (by omega : 4 + k ≠ 1),
        ite_eq_right (by omega : 4 + k ≠ 2), ite_eq_right (by omega : 4 + k ≠ 3),
        ite_eq_right (by omega : ¬4 + k < k + 4), ite_eq_left (by omega : 4 + k = k + 4)]
      exact UInt8.toNat_ofNat_of_lt' (by change r < 256; omega))
  simpa only [longMatchLength, Nat.add_comm 4 k, Nat.add_assoc] using h

theorem longMatchBlock_first (k r cap : Nat) (hr : r < 255)
    (hc : longMatchLength k r ≤ cap) :
    sequence (longMatchBlock k r) cap 0 =
      some (⟨longMatchHead k r, some ⟨1, longMatchLength k r⟩⟩, k + 5) := by
  have p0 : 0 < (longMatchBlock k r).size := by simp
  have p2 : 2 < (longMatchBlock k r).size := by simp
  have p3 : 3 < (longMatchBlock k r).size := by simp
  have t0 : (longMatchBlock k r)[0]'p0 = 0x1f := by rw [longMatchBlock_get]; rfl
  have t2 : (longMatchBlock k r)[2]'p2 = 1 := by rw [longMatchBlock_get]; rfl
  have t3 : (longMatchBlock k r)[3]'p3 = 0 := by rw [longMatchBlock_get]; rfl
  have cp : 19 ≤ cap := by unfold longMatchLength at hc; omega
  have hl : readLength (longMatchBlock k r) cap 15 4 4 =
      some (longMatchLength k r, k + 5) := by
    simp only [readLength, ite_eq_right (by omega : ¬15 + 4 > cap)]
    exact longMatchBlock_extension k r cap hr hc
  have lit : readLength (longMatchBlock k r) cap 1 0 1 = some (1, 1) := by
    simp [readLength, show cap ≠ 0 by omega]
  simp [sequence, t0, t2, t3, lit, hl, longMatchHead]

theorem longMatchBlock_final (k r cap : Nat) (hc : 5 ≤ cap) :
    sequence (longMatchBlock k r) cap (k + 5) =
      some (⟨longMatchTail k r, none⟩, k + 11) := by
  have hp : k + 5 < (longMatchBlock k r).size := by simp
  have token : (longMatchBlock k r)[k + 5]'hp = 0x50 := by
    rw [longMatchBlock_get]
    simp only [ite_eq_right (by omega : k + 5 ≠ 0), ite_eq_right (by omega : k + 5 ≠ 1),
      ite_eq_right (by omega : k + 5 ≠ 2), ite_eq_right (by omega : k + 5 ≠ 3),
      ite_eq_right (by omega : ¬k + 5 < k + 4), ite_eq_right (by omega : k + 5 ≠ k + 4),
      ite_true]
  have lit : readLength (longMatchBlock k r) cap 5 0 (k + 5 + 1) = some (5, k + 6) := by
    simp [readLength, Nat.not_lt.mpr hc]
  simp [sequence, token, lit, longMatchTail]

theorem longMatchBlock_decode (k r cap : Nat) (hr : r < 255)
    (hn : (longMatchBlock k r).size ≤ maxBytes) (hcap : cap ≤ maxBytes)
    (hroom : 1 + longMatchLength k r ≤ cap) :
    decode (longMatchBlock k r) cap =
      if 25 + 255 * k + r ≤ cap then some (longMatchOutput k r) else none := by
  have lenCap : longMatchLength k r ≤ cap := by omega
  have cp : cap ≠ 0 := by unfold longMatchLength at hroom; omega
  have five : 5 ≤ cap := by unfold longMatchLength at hroom; omega
  have progress : 0 < k + 5 ∧ k + 5 ≤ (longMatchBlock k r).size := by simp
  have first : sequences (longMatchBlock k r) cap 0 ByteArray.empty none =
      sequences (longMatchBlock k r) cap (k + 5)
        (longMatchHead k r ++ matchBytes (longMatchHead k r) 1 (longMatchLength k r)) (some 1) := by
    rw [sequences]
    simp [longMatchBlock_first k r cap hr lenCap, cp, Nat.not_lt.mpr hroom, progress]
  have final : sequences (longMatchBlock k r) cap (k + 5)
        (longMatchHead k r ++ matchBytes (longMatchHead k r) 1 (longMatchLength k r)) (some 1) =
      if 25 + 255 * k + r ≤ cap then some (longMatchOutput k r) else none := by
    rw [sequences]
    have endBound : 13 ≤ 1 + longMatchLength k r + 5 := by unfold longMatchLength; omega
    have total : 1 + longMatchLength k r + 5 = 25 + 255 * k + r := by unfold longMatchLength; omega
    rw [total] at endBound
    by_cases fits : 25 + 255 * k + r ≤ cap
    · simp [longMatchBlock_final k r cap five, ending, endBound, total,
        longMatchOutput, fits, Nat.not_lt.mpr fits]
    · simp [longMatchBlock_final k r cap five, ending, total,
        longMatchOutput, fits, show cap < 25 + 255 * k + r by omega]
  simp only [longMatchBlock_size] at hn
  by_cases fits : 25 + 255 * k + r ≤ cap
  · simp [decode, hn, hcap, cp, first, final, fits]
  · simp [decode, hn, hcap, cp, first, final, fits]

/-- [observed] Full decoded output reaches 2^30 bytes at exact capacity. -/
theorem decodedAtLimit :
    (longMatchOutput 4210752 39).size = maxBytes ∧
    decode (longMatchBlock 4210752 39) maxBytes = some (longMatchOutput 4210752 39) := by
  constructor
  · simp only [longMatchOutput_size, maxBytes]
  · rw [longMatchBlock_decode]
    · rw [ite_eq_left (by decide)]
    · decide
    · simp only [longMatchBlock_size, maxBytes] <;> decide
    · exact Nat.le_refl _
    · decide

theorem decodedLimitCapacityOneShort :
    decode (longMatchBlock 4210752 39) (maxBytes - 1) = none := by
  rw [longMatchBlock_decode]
  · rw [ite_eq_right (by decide)]
  · decide
  · simp only [longMatchBlock_size, maxBytes] <;> decide
  · exact Nat.sub_le _ _
  · decide

end Lz4Spec
