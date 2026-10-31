import Lz4W.Machine

/-! [observed] Periodic history transfer facts for the W, P and T copy paths.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — increasing-byte recurrence.
-/
namespace Lz4W.Paths.W
open Validator
open Machine

set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

def output (history : ByteArray) (distance count : Nat) : ByteArray :=
  history ++ Lz4Spec.matchBytes history distance count

@[simp] theorem output_size (history : ByteArray) (distance count : Nat) :
    (output history distance count).size = history.size + count := by
  simp [output]

theorem output_prefix (history : ByteArray) (distance small large i : Nat)
    (hle : small ≤ large) (hi : i < history.size + small) :
    (output history distance small)[i]! = (output history distance large)[i]! := by
  by_cases hh : i < history.size
  · rw [getElem!_pos _ _ (by simp; omega), getElem!_pos _ _ (by simp; omega)]
    simp only [output, ByteArray.getElem_append_left hh]
  · have hs : i - history.size < small := by omega
    have hl : i - history.size < large := by omega
    have he : i = history.size + (i - history.size) := by omega
    rw [he]
    exact (Lz4Spec.expanded_match_get history distance small _ hs).trans
      (Lz4Spec.expanded_match_get history distance large _ hl).symm

@[simp] theorem bytes_get (m : Mem) (base : Addr) (count i : Nat) (hi : i < count) :
    (bytes m base count)[i]! = UInt8.ofNat (m (ptr base i)).toNat := by
  rw [getElem!_pos _ _ (by simpa using hi)]
  simp [bytes, ByteArray.getElem_eq_getElem_data]

/-- [observed] A snapshot transfer of n ≤ distance bytes extends an already
periodic prefix. Each source byte belongs to the prefix before this transfer;
the next transfer can consume this theorem's newly established prefix. -/
theorem periodic_transfer (history : ByteArray) (distance done count : Nat)
    (before after : Mem) (base : Addr)
    (positive : 0 < distance) (historyBound : distance ≤ history.size)
    (widthBound : count ≤ distance)
    (hprefix : bytes before base (history.size + done) = output history distance done)
    (preserved : ∀ i, i < history.size + done → after (ptr base i) = before (ptr base i))
    (copied : ∀ i, i < count →
      after (ptr base (history.size + done + i)) =
        before (ptr base (history.size + done + i - distance))) :
    bytes after base (history.size + done + count) = output history distance (done + count) := by
  apply ByteArray.ext_getElem
  · simp [Nat.add_assoc]
  · intro i hi hj
    rw [← getElem!_pos (bytes after base (history.size + done + count)) i hi,
      ← getElem!_pos (output history distance (done + count)) i hj]
    rw [bytes_get _ _ _ _ (by simpa using hi)]
    by_cases old : i < history.size + done
    · rw [preserved i old, ← bytes_get before base _ i old, hprefix]
      exact output_prefix history distance done (done + count) i (by omega) old
    · have relative : i = history.size + done + (i - (history.size + done)) := by omega
      have hc : i - (history.size + done) < count := by simp only [bytes_size] at hi; omega
      rw [relative, copied _ hc]
      have sourceBound : history.size + done + (i - (history.size + done)) - distance < history.size + done := by omega
      rw [← bytes_get before base _ _ sourceBound, hprefix,
        output_prefix history distance done (done + count) _ (by omega) sourceBound]
      have recurrence := Lz4Spec.match_recurrence history distance (done + count)
        (done + (i - (history.size + done))) positive historyBound (by omega)
      simpa only [output, Nat.add_assoc] using recurrence.symm

/-- [observed] A concrete readLE/writeLE snapshot has the transfer premises.
No wrapping is needed only to keep its store disjoint from the old prefix. -/
theorem writeLE_periodic (history : ByteArray) (distance done count : Nat)
    (m : Mem) (base : Addr)
    (positive : 0 < distance) (historyBound : distance ≤ history.size)
    (widthBound : count ≤ distance) (bound : history.size + done + count < 2^64)
    (hprefix : bytes m base (history.size + done) = output history distance done) :
    bytes (m.writeLE (ptr base (history.size + done)) count
      (m.readLE (ptr base (history.size + done - distance)) count))
      base (history.size + done + count) = output history distance (done + count) := by
  apply periodic_transfer history distance done count m _ base positive historyBound widthBound hprefix
  · intro i hi
    apply Showcase.writeLE_frame
    intro j hj he
    change ptr base i = ptr (ptr base (history.size + done)) j at he
    rw [ptr_ptr] at he
    have := ptr_injective base (by omega) (by omega) he
    omega
  · intro i hi
    have hw := writeLE_byte m (ptr base (history.size + done)) count
      (m.readLE (ptr base (history.size + done - distance)) count) (by omega) i hi
    rw [ptr_ptr] at hw
    rw [hw, Showcase.readLE_byte _ _ _ i hi]
    change m (ptr (ptr base (history.size + done - distance)) i) = _
    rw [ptr_ptr]
    congr 2
    omega

/-- [observed] Restoring the logical cursor discards a wild suffix without
changing any byte of the logical output. -/
theorem discard_suffix (history : ByteArray) (distance logical physical : Nat)
    (m : Mem) (base : Addr) (hle : logical ≤ physical)
    (hprefix : bytes m base (history.size + physical) = output history distance physical) :
    bytes m base (history.size + logical) = output history distance logical := by
  apply ByteArray.ext_getElem (by simp)
  intro i hi hj
  rw [← getElem!_pos (bytes m base (history.size + logical)) i hi,
    ← getElem!_pos (output history distance logical) i hj,
    bytes_get _ _ _ _ (by simpa using hi),
    ← bytes_get m base (history.size + physical) i (by simp at hi; omega), hprefix]
  exact (output_prefix history distance logical physical i hle (by simpa using hi)).symm

#print axioms output_prefix
#print axioms periodic_transfer
#print axioms writeLE_periodic
#print axioms discard_suffix
end Lz4W.Paths.W
