import Lz4W.Machine

/-! [inferred] Local periodic-prefix and exact-transfer facts for slice T.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — loads use initialized history.
-/
namespace Lz4W.Paths.T
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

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
    Prefix (m.writeLE (ptr dst k) width v) dst out (k+width) :=
  write_prefix m dst out k width v hk (by omega) (by omega) h hv

#print axioms prefix_of_bytes
#print axioms bytes_of_prefix
#print axioms periodic_read
#print axioms prefix_write
end Lz4W.Paths.T
