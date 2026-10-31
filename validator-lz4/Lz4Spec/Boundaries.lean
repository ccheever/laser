import Lz4Spec.Properties
import Lz4Spec.Sanity

/-! [observed] Symbolic boundary witnesses: the kernel does not construct a
one-GiB array to prove that the inclusive input limit can actually be reached. -/
namespace Lz4Spec

def literalLength (k r : Nat) : Nat := 15 + 255 * k + r

def literalBlock (k r : Nat) : ByteArray :=
  ⟨Array.ofFn fun i : Fin (k + 2 + literalLength k r) =>
    if i.val = 0 then 0xf0
    else if i.val ≤ k then 255
    else if i.val = k + 1 then UInt8.ofNat r
    else 120⟩

def literalOutput (k r : Nat) : ByteArray :=
  ⟨Array.replicate (literalLength k r) 120⟩

@[simp] theorem literalBlock_size (k r : Nat) :
    (literalBlock k r).size = k + 2 + literalLength k r := by
  change (Array.ofFn _).size = _
  exact Array.size_ofFn

@[simp] theorem literalOutput_size (k r : Nat) :
    (literalOutput k r).size = literalLength k r := by
  change (Array.replicate _ _).size = _
  exact Array.size_replicate

theorem literalBlock_get (k r i : Nat) (hi : i < (literalBlock k r).size) :
    (literalBlock k r)[i]'hi =
      if i = 0 then 0xf0 else if i ≤ k then 255
      else if i = k + 1 then UInt8.ofNat r else 120 := by
  simp only [literalBlock, ByteArray.getElem_eq_getElem_data, Array.getElem_ofFn]

theorem extension_run (input : ByteArray) (cap p total k r : Nat)
    (hr : r < 255) (hend : p + k < input.size)
    (hcap : total + 255 * k + r ≤ cap)
    (hbytes : ∀ j, j < k → input[p + j]! = 255)
    (hlast : input[p + k]!.toNat = r) :
    extension input cap p total = some (total + 255 * k + r, p + k + 1) := by
  induction k generalizing p total with
  | zero =>
    have hp : p < input.size := by omega
    have hb : input[p].toNat = r := by
      simpa only [Nat.add_zero, getElem!_pos input p hp] using hlast
    rw [extension]
    simp only [dite_eq_left hp, hb]
    simp only [Nat.mul_zero, Nat.add_zero] at hcap ⊢
    rw [ite_eq_right (by omega), ite_eq_right (by omega)]
  | succ k ih =>
    have hp : p < input.size := by omega
    have hb : input[p].toNat = 255 := by
      have h := hbytes 0 (by omega)
      simp only [Nat.add_zero, getElem!_pos input p hp] at h
      rw [h]
      decide
    rw [extension]
    simp only [dite_eq_left hp, hb]
    rw [ite_eq_right (by omega)]
    simp only [ite_true]
    have remaining : total + 255 + 255 * k + r ≤ cap := by omega
    have endBound : p + 1 + k < input.size := by omega
    have more : ∀ j, j < k → input[p + 1 + j]! = 255 := by
      intro j hj
      have h := hbytes (j + 1) (by omega)
      simpa only [Nat.add_assoc, Nat.add_comm 1 j] using h
    have last : input[p + 1 + k]!.toNat = r := by
      simpa only [Nat.add_assoc, Nat.add_comm 1 k] using hlast
    have h := ih (p + 1) (total + 255) endBound remaining more last
    have eq1 : total + 255 + 255 * k + r = total + 255 * (k + 1) + r := by omega
    have eq2 : p + 1 + k + 1 = p + (k + 1) + 1 := by omega
    simpa only [eq1, eq2] using h

theorem literalBlock_extension (k r cap : Nat) (hr : r < 255)
    (hc : literalLength k r ≤ cap) :
    extension (literalBlock k r) cap 1 15 = some (literalLength k r, k + 2) := by
  have h := extension_run (literalBlock k r) cap 1 15 k r hr
    (by simp only [literalBlock_size, literalLength]; omega) hc
    (by
      intro j hj
      have hi : 1 + j < (literalBlock k r).size := by
        simp only [literalBlock_size, literalLength]
        omega
      rw [getElem!_pos (literalBlock k r) (1 + j) hi, literalBlock_get]
      simp only [ite_eq_right (by omega : 1 + j ≠ 0), ite_eq_left (by omega : 1 + j ≤ k)])
    (by
      have hi : 1 + k < (literalBlock k r).size := by
        simp only [literalBlock_size, literalLength]
        omega
      rw [getElem!_pos (literalBlock k r) (1 + k) hi, literalBlock_get]
      simp only [ite_eq_right (by omega : 1 + k ≠ 0),
        ite_eq_right (by omega : ¬1 + k ≤ k),
        ite_eq_left (by omega : 1 + k = k + 1)]
      exact UInt8.toNat_ofNat_of_lt' (by change r < 256; omega))
  simpa only [literalLength, Nat.add_comm 1 k, Nat.add_assoc] using h

theorem literalBlock_extract (k r : Nat) :
    (literalBlock k r).extract (k + 2) (k + 2 + literalLength k r) = literalOutput k r := by
  apply ByteArray.ext_getElem
  · simp only [ByteArray.size_extract, literalBlock_size, literalOutput_size, Nat.min_self,
      Nat.add_sub_cancel_left]
  · intro i hi hi'
    rw [ByteArray.getElem_extract, literalBlock_get]
    have bound : i < literalLength k r := by simpa only [literalOutput_size] using hi'
    simp only [ite_eq_right (by omega : ¬(k + 2 + i = 0)),
      ite_eq_right (by omega : ¬(k + 2 + i ≤ k)),
      ite_eq_right (by omega : ¬(k + 2 + i = k + 1))]
    simp only [literalOutput, ByteArray.getElem_eq_getElem_data, Array.getElem_replicate]

theorem literalBlock_sequence (k r cap : Nat) (hr : r < 255)
    (hc : literalLength k r ≤ cap) :
    sequence (literalBlock k r) cap 0 =
      some (⟨literalOutput k r, none⟩, (literalBlock k r).size) := by
  have hp : 0 < (literalBlock k r).size := by
    simp only [literalBlock_size, literalLength]
    omega
  have token : (literalBlock k r)[0]'hp = 0xf0 := by
    rw [literalBlock_get]
    rfl
  have hl : readLength (literalBlock k r) cap 15 0 1 =
      some (literalLength k r, k + 2) := by
    have startBound : ¬15 + 0 > cap := by unfold literalLength at hc; omega
    simp only [readLength, ite_eq_right startBound, Nat.add_zero]
    exact literalBlock_extension k r cap hr hc
  simp [sequence, token, hl, literalBlock_extract]

theorem literalBlock_decode (k r cap : Nat) (hr : r < 255)
    (hc : literalLength k r ≤ cap)
    (hn : (literalBlock k r).size ≤ maxBytes) (hcap : cap ≤ maxBytes) :
    decode (literalBlock k r) cap = some (literalOutput k r) := by
  have cp : cap ≠ 0 := by unfold literalLength at hc; omega
  have hs : sequences (literalBlock k r) cap 0 ByteArray.empty none =
      some (literalOutput k r) := by
    rw [sequences]
    simp [literalBlock_sequence k r cap hr hc, hc, ending]
  simp only [literalBlock_size] at hn
  simp [decode, cp, hn, hcap, hs, literalOutput_size, hc]

/-- [observed] A real accepted block at exactly the inclusive compressed-size
limit, with all decoded bytes specified. The array remains symbolic. -/
theorem inputAtLimit :
    (literalBlock 4194303 239).size = maxBytes ∧
    decode (literalBlock 4194303 239) maxBytes = some (literalOutput 4194303 239) := by
  constructor
  · simp only [literalBlock_size, literalLength, maxBytes]
  · exact literalBlock_decode _ _ _ (by decide) (by decide)
      (by simp only [literalBlock_size, literalLength, maxBytes] <;> decide) (Nat.le_refl _)

theorem inputJustInsideLimit :
    (literalBlock 4194303 238).size = maxBytes - 1 ∧
    decode (literalBlock 4194303 238) maxBytes = some (literalOutput 4194303 238) := by
  constructor
  · simp only [literalBlock_size, literalLength, maxBytes]
  · exact literalBlock_decode _ _ _ (by decide) (by decide)
      (by simp only [literalBlock_size, literalLength, maxBytes] <;> decide) (Nat.le_refl _)

theorem inputJustOutsideLimit :
    (literalBlock 4194303 240).size = maxBytes + 1 ∧
    decode (literalBlock 4194303 240) maxBytes = none := by
  constructor
  · simp only [literalBlock_size, literalLength, maxBytes]
  · apply inputAboveLimit
    simp only [literalBlock_size, literalLength, maxBytes]
    decide

end Lz4Spec
