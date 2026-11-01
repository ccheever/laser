import Lz4W.Machine.Memory

/-! [observed] Initialized byte prefixes and snapshot transfers shared by copy paths.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — each load consumes the prefix established before its store.
-/
namespace Lz4W.Machine
open Validator Arm64
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

abbrev byteAt (out : ByteArray) (j : Nat) : Validator.Byte := BitVec.ofNat 8 out[j]!.toNat

/-- [inferred] An initialized prefix of a specified logical byte array. -/
def Prefix (m : Mem) (dst : Addr) (out : ByteArray) (n : Nat) : Prop :=
  ∀ j, j < n → m (ptr dst j) = BitVec.ofNat 8 out[j]!.toNat

theorem bytes_get (m : Mem) (dst : Addr) (n j : Nat) (hj : j < n) :
    BitVec.ofNat 8 (bytes m dst n)[j]!.toNat = m (ptr dst j) := by
  rw [getElem!_pos (bytes m dst n) j (by simpa using hj)]
  simp [bytes, ByteArray.getElem_eq_getElem_data]

theorem prefix_of_bytes (m : Mem) (dst : Addr) (out : ByteArray)
    (h : bytes m dst out.size = out) : Prefix m dst out out.size := by
  intro j hj
  rw [← h]
  exact (bytes_get m dst out.size j hj).symm

theorem bytes_of_prefix (m : Mem) (dst : Addr) (out : ByteArray)
    (h : Prefix m dst out out.size) : bytes m dst out.size = out := by
  apply ByteArray.ext
  apply Array.ext
  · simp
  · intro j hj hj'
    have hj : j < out.size := by simpa using hj
    have he := h j hj
    have he := congrArg BitVec.toNat he
    simpa [bytes, ByteArray.getElem_eq_getElem_data, getElem!_pos out j hj] using
      congrArg UInt8.ofNat he

/-- [observed] A store extends an initialized prefix when its lanes are the
specified next bytes; all earlier bytes survive, even with unaligned pointers. -/
theorem write_prefix (m : Mem) (dst : Addr) (out : ByteArray) (n count : Nat)
    (v : BitVec (8*count)) (_hsize : n + count ≤ out.size)
    (hbound : n + count < 2^64) (hcount : count ≤ 2^64)
    (hp : Prefix m dst out n)
    (hv : ∀ j, j < count → v.extractLsb' (8*j) 8 = BitVec.ofNat 8 out[n+j]!.toNat) :
    Prefix (m.writeLE (ptr dst n) count v) dst out (n+count) := by
  intro j hj
  by_cases old : j < n
  · rw [Showcase.writeLE_frame]
    · exact hp j old
    · intro k hk he
      change ptr dst j = ptr (ptr dst n) k at he
      rw [ptr_ptr] at he
      have := ptr_injective dst (by omega) (by omega) he
      omega
  · have je : j = n + (j-n) := by omega
    rw [je, ← ptr_ptr, writeLE_byte _ _ _ _ hcount _ (by omega)]
    simpa only [← je] using hv (j-n) (by omega)

/-- [observed] The next transfer sees the preceding store's initialized prefix.
This is usable for scalar or vector loads because it is stated on readLE. -/
theorem transfer_prefix (m : Mem) (dst : Addr) (out : ByteArray)
    (n off count : Nat) (hsize : n + count ≤ out.size)
    (hbound : n + count < 2^64) (hcount : count ≤ 2^64)
    (hoff : off + count ≤ n) (hp : Prefix m dst out n)
    (heq : ∀ j, j < count → out[n+j]! = out[off+j]!) :
    Prefix (m.writeLE (ptr dst n) count (m.readLE (ptr dst off) count))
      dst out (n+count) := by
  apply write_prefix m dst out n count _ hsize hbound hcount hp
  intro j hj
  rw [Showcase.readLE_byte _ _ _ _ hj]
  change m (ptr (ptr dst off) j) = _
  rw [ptr_ptr, hp _ (by omega), heq j hj]

theorem prefix_mono {m : Mem} {dst : Addr} {out : ByteArray} {n k : Nat}
    (h : Prefix m dst out n) (hk : k ≤ n) : Prefix m dst out k :=
  fun j hj => h j (by omega)

end Lz4W.Machine
