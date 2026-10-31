import Lz4W.Machine

/-! [inferred] Local periodic-prefix and exact-transfer facts for slice T.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — loads use initialized history.
-/
namespace Lz4W.Paths.T
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

abbrev byteAt (out : ByteArray) (j : Nat) : Byte := BitVec.ofNat 8 out[j]!.toNat

def Prefix (m : Mem) (dst : Addr) (out : ByteArray) (n : Nat) : Prop :=
  ∀ j, j < n → m (ptr dst j) = byteAt out j

theorem prefix_of_bytes (m : Mem) (dst : Addr) (out : ByteArray)
    (h : bytes m dst out.size = out) : Prefix m dst out out.size := by
  intro j hj
  have he := congrArg (fun b : ByteArray => b[j]!) h
  have hb : j < (bytes m dst out.size).size := by simpa only [bytes_size] using hj
  rw [getElem!_pos (bytes m dst out.size) j hb] at he
  simp only [bytes, ByteArray.getElem_eq_getElem_data, Array.getElem_ofFn] at he
  unfold byteAt
  rw [← he]
  simp only [UInt8.toNat_ofNat', Nat.mod_eq_of_lt (m (ptr dst j)).isLt,
    BitVec.ofNat_toNat]
  rfl

theorem bytes_of_prefix (m : Mem) (dst : Addr) (out : ByteArray)
    (h : Prefix m dst out out.size) : bytes m dst out.size = out := by
  apply ByteArray.ext
  apply Array.ext
  · simp only [bytes, Array.size_ofFn, ByteArray.size]
  · intro j hj hk
    have he := h j (by simpa only [bytes, Array.size_ofFn] using hj)
    simp only [bytes, Array.getElem_ofFn, he, byteAt, BitVec.toNat_ofNat]
    rw [Nat.mod_eq_of_lt (UInt8.toNat_lt _)]
    simpa only [getElem!_pos out j (by simpa only [ByteArray.size] using hk), ByteArray.getElem_eq_getElem_data] using
      UInt8.ofNat_toNat (x := out[j]!)

theorem prefix_mono {m : Mem} {dst : Addr} {out : ByteArray} {n k : Nat}
    (h : Prefix m dst out n) (hk : k ≤ n) : Prefix m dst out k :=
  fun j hj => h j (by omega)

theorem prefix_append_match (m : Mem) (dst : Addr) (history : ByteArray) (off len : Nat)
    (h : Prefix m dst history history.size) :
    Prefix m dst (history ++ Lz4Spec.matchBytes history off len) history.size := by
  intro j hj
  rw [h j hj]
  simp [byteAt, getElem!_pos history j hj,
    getElem!_pos (history ++ Lz4Spec.matchBytes history off len) j
      (by simp; omega), ByteArray.getElem_append_left hj]

theorem periodic_read (m : Mem) (dst : Addr) (history : ByteArray) (off len k width : Nat)
    (ho : 0 < off) (hh : off ≤ history.size) (hw : width ≤ off)
    (hk : k + width ≤ len)
    (h : Prefix m dst (history ++ Lz4Spec.matchBytes history off len) (history.size+k)) :
    ∀ j, j < width →
      m (ptr dst (history.size - off + k + j)) =
        byteAt (history ++ Lz4Spec.matchBytes history off len) (history.size+k+j) := by
  intro j hj
  have hb : history.size - off + k + j < history.size + k := by omega
  rw [h _ hb]
  have he := Lz4Spec.match_recurrence history off len (k+j) ho hh (by omega)
  dsimp at he
  have index : history.size + (k+j) - off = history.size-off+k+j := by omega
  simpa only [byteAt, index, Nat.add_assoc] using (congrArg (fun b : UInt8 => BitVec.ofNat 8 b.toNat) he).symm

theorem prefix_write (m : Mem) (dst : Addr) (out : ByteArray) (k width : Nat)
    (hn : out.size < 2^64) (hk : k + width ≤ out.size)
    (h : Prefix m dst out k) (v : BitVec (8*width))
    (hv : ∀ j, j < width → v.extractLsb' (8*j) 8 = byteAt out (k+j)) :
    Prefix (m.writeLE (ptr dst k) width v) dst out (k+width) := by
  intro j hj
  by_cases old : j < k
  · rw [Showcase.writeLE_frame]
    · exact h j old
    · intro i hi he
      have he' : ptr dst j = ptr dst (k+i) := by
        change ptr dst j = ptr (ptr dst k) i at he
        simpa only [ptr_ptr] using he
      have := ptr_injective dst (by omega) (by omega) he'
      omega
  · have index : j = k + (j-k) := by omega
    rw [index, ← ptr_ptr, writeLE_byte _ _ _ _ (by omega) (j-k) (by omega), hv (j-k) (by omega)]

#print axioms prefix_of_bytes
#print axioms bytes_of_prefix
#print axioms periodic_read
#print axioms prefix_write
end Lz4W.Paths.T
