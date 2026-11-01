import Lz4W.Paths.SAbstract

/-! [observed] Source bytes, literal prefixes, and the 8+8+2 periodic copy.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — logical history, not a memmove snapshot.
-/
namespace Lz4W.Paths.S
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem snapshot_byte (m : Mem) (src : Addr) (n : Nat) (input : ByteArray)
    (hs : bytes m src n = input) (p : Nat) (hp : p < n) :
    m (ptr src p) = BitVec.ofNat 8 input[p]!.toNat := by
  rw [← hs]
  exact (bytes_get m src n p hp).symm

theorem snapshot_half (m : Mem) (src : Addr) (n : Nat) (input : ByteArray)
    (hs : bytes m src n = input) (p : Nat) (hp : p+1 < n) :
    (m.readLE (ptr src p) 2).setWidth 64 = BitVec.ofNat 64 (offsetValue input p) := by
  have hb0 := snapshot_byte m src n input hs p (by omega)
  have hb1 := snapshot_byte m src n input hs (p+1) hp
  have hp1 : ptr src p + 1 = ptr src (p+1) := by
    change ptr (ptr src p) 1 = ptr src (p+1)
    exact ptr_ptr src p 1
  apply BitVec.eq_of_toNat_eq
  simp only [Mem.readLE, BitVec.toNat_setWidth, BitVec.toNat_cast, BitVec.toNat_append,
    BitVec.toNat_ofNat]
  rw [hp1, hb0, hb1]
  have h0 := (input[p]!).toNat_lt
  have h1 := (input[p+1]!).toNat_lt
  simp only [BitVec.toNat_ofNat, Nat.mod_eq_of_lt h0, Nat.mod_eq_of_lt h1,
    Nat.zero_mod, Nat.zero_shiftLeft, Nat.zero_or]
  rw [← Nat.shiftLeft_add_eq_or_of_lt h0]
  simp only [Nat.shiftLeft_eq]
  unfold offsetValue
  omega

theorem offset_bound (src : ByteArray) (p : Nat) : offsetValue src p < 65536 := by
  have h0 := (src[p]!).toNat_lt
  have h1 := (src[p+1]!).toNat_lt
  unfold offsetValue
  omega

/-- [observed] A 16-byte physical literal store establishes the exact shorter
logical literal run while preserving the earlier initialized history. -/
theorem literal_store (m : Mem) (src dst : Addr) (n p len : Nat)
    (input history : ByteArray) (hs : bytes m src n = input)
    (hh : bytes m dst history.size = history) (hi : p+16 ≤ n) (hl : len ≤ 16)
    (hb : history.size+16 < 2^64) :
    bytes (m.writeLE (ptr dst history.size) 16 (m.readLE (ptr src p) 16)) dst
      (history ++ input.extract p (p+len)).size = history ++ input.extract p (p+len) := by
  have hinput : input.size = n := by rw [← hs]; simp
  have hlen : (input.extract p (p+len)).size = len := by
    simp [ByteArray.size_extract, hinput, Nat.min_eq_left (by omega : p+len ≤ n)]
  apply bytes_of_prefix _ _ _
  intro j hj
  simp only [ByteArray.size_append, hlen] at hj
  by_cases old : j < history.size
  · rw [Showcase.writeLE_frame]
    · rw [snapshot_byte m dst history.size history hh j old]
      congr 1
      rw [getElem!_pos (history ++ input.extract p (p+len)) j (by simp only [ByteArray.size_append, hlen]; omega),
        ByteArray.getElem_append_left old, getElem!_pos history j old]
    · intro k hk he
      change ptr dst j = ptr (ptr dst history.size) k at he
      rw [ptr_ptr] at he
      have := ptr_injective dst (by omega) (by omega) he
      omega
  · let k := j-history.size
    have hk : k < len := by omega
    have je : j = history.size+k := by omega
    rw [je, ← ptr_ptr, writeLE_byte _ _ _ _ (by decide) k (by omega),
      Showcase.readLE_byte _ _ _ _ (by omega)]
    change m (ptr (ptr src p) k) = _
    rw [ptr_ptr, snapshot_byte m src n input hs _ (by omega)]
    congr 1
    rw [getElem!_pos (history ++ input.extract p (p+len)) (history.size+k) (by simp only [ByteArray.size_append, hlen]; omega),
      ByteArray.getElem_append_right (by omega)]
    simp only [Nat.add_sub_cancel_left]
    rw [ByteArray.getElem_extract]
    exact congrArg UInt8.toNat (getElem!_pos input (p+k) (by omega))

/-- [observed] Correct history is a prefix of every periodic expansion. -/
theorem match_initial (m : Mem) (dst : Addr) (history : ByteArray) (off len : Nat)
    (hh : bytes m dst history.size = history) :
    Prefix m dst (history ++ Lz4Spec.matchBytes history off len) history.size := by
  intro j hj
  rw [snapshot_byte m dst history.size history hh j hj]
  congr 1
  rw [getElem!_pos (history ++ Lz4Spec.matchBytes history off len) j (by simp only [ByteArray.size_append, Lz4Spec.matchBytes_size]; omega), ByteArray.getElem_append_left hj,
    getElem!_pos history j hj]

def matchMem18 (m : Mem) (dst : Addr) (n off : Nat) : Mem :=
  let m1 := m.writeLE (ptr dst n) 8 (m.readLE (ptr dst (n-off)) 8)
  let m2 := m1.writeLE (ptr dst (n+8)) 8 (m1.readLE (ptr dst (n-off+8)) 8)
  m2.writeLE (ptr dst (n+16)) 2 (m2.readLE (ptr dst (n-off+16)) 2)

/-- [observed] The middle and final loads use m1 and m2 respectively, so this
covers offsets 8–17 without treating speculative bytes as initial history. -/
theorem match18_prefix (m : Mem) (dst : Addr) (history : ByteArray) (off : Nat)
    (ho : 8 ≤ off) (hh : off ≤ history.size) (hb : history.size+18 < 2^64)
    (hp : bytes m dst history.size = history) :
    Prefix (matchMem18 m dst history.size off) dst
      (history ++ Lz4Spec.matchBytes history off 18) (history.size+18) := by
  let target := history ++ Lz4Spec.matchBytes history off 18
  let m1 := m.writeLE (ptr dst history.size) 8 (m.readLE (ptr dst (history.size-off)) 8)
  let m2 := m1.writeLE (ptr dst (history.size+8)) 8 (m1.readLE (ptr dst (history.size-off+8)) 8)
  have h0 : Prefix m dst target (history.size+0) := by
    simpa only [Nat.add_zero] using match_initial m dst history off 18 hp
  have h1 : Prefix m1 dst target (history.size+8) := by
    simpa only [Nat.add_zero] using
      match_transfer m dst history off 18 0 8 (by omega) hh (by omega) (by omega) hb h0
  have e8 : history.size+8-off = history.size-off+8 := by omega
  have e16 : history.size+16-off = history.size-off+16 := by omega
  have h2 : Prefix m2 dst target (history.size+16) := by
    simpa only [e8, show history.size+8+8 = history.size+16 by omega] using
      match_transfer m1 dst history off 18 8 8 (by omega) hh (by omega) (by omega) hb h1
  have h3 := match_transfer m2 dst history off 18 16 2 (by omega) hh (by omega) (by omega) hb h2
  change Prefix (m2.writeLE (ptr dst (history.size+16)) 2
    (m2.readLE (ptr dst (history.size-off+16)) 2)) dst target (history.size+18)
  simpa only [e16, show history.size+16+2 = history.size+18 by omega] using h3

/-- [observed] Discard the physical speculative suffix when restoring LoopInv. -/
theorem match18_take (m : Mem) (dst : Addr) (history : ByteArray) (off len : Nat)
    (ho : 8 ≤ off) (hh : off ≤ history.size) (hl : len ≤ 18)
    (hb : history.size+18 < 2^64) (hp : bytes m dst history.size = history) :
    bytes (matchMem18 m dst history.size off) dst
      (history ++ Lz4Spec.matchBytes history off len).size =
      history ++ Lz4Spec.matchBytes history off len := by
  have hx := match18_prefix m dst history off ho hh hb hp
  apply bytes_of_prefix _ _ _
  intro j hj
  simp only [ByteArray.size_append, Lz4Spec.matchBytes_size] at hj
  rw [hx j (by omega)]
  congr 1
  by_cases old : j < history.size
  · rw [getElem!_pos (history ++ Lz4Spec.matchBytes history off 18) j (by simp only [ByteArray.size_append, Lz4Spec.matchBytes_size]; omega), ByteArray.getElem_append_left old,
      getElem!_pos (history ++ Lz4Spec.matchBytes history off len) j (by simp only [ByteArray.size_append, Lz4Spec.matchBytes_size]; omega), ByteArray.getElem_append_left old]
  · have je : j = history.size+(j-history.size) := by omega
    rw [je, Lz4Spec.expanded_match_get _ _ _ _ (by omega),
      Lz4Spec.expanded_match_get _ _ _ _ (by omega)]

end Lz4W.Paths.S
