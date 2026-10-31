import Lz4W.Machine

/-! [inferred] Local periodic-copy facts for lane P. The byte model retains
the complete old history, then repeats its last `off` bytes. Transfer lemmas
record the initialized prefix explicitly, including a speculative suffix.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — sequential small-offset copies.
-/
namespace Lz4W.Paths.P
open Validator Arm64
open Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

def byteOf (b : UInt8) : Byte := BitVec.ofNat 8 b.toNat

def modelByte (history : ByteArray) (off i : Nat) : Byte :=
  byteOf (if i < history.size then history[i]!
    else history[history.size - off + (i - history.size) % off]!)

def Prefix (dst : Addr) (history : ByteArray) (off written : Nat) (m : Mem) : Prop :=
  ∀ i, i < history.size + written → m (ptr dst i) = modelByte history off i

theorem modelByte_old (history : ByteArray) (off i : Nat) (hi : i < history.size) :
    modelByte history off i = byteOf history[i]! := by
  simp [modelByte, hi]

theorem modelByte_new (history : ByteArray) (off i : Nat) :
    modelByte history off (history.size + i) =
      byteOf history[history.size - off + i % off]! := by
  simp [modelByte, show ¬history.size + i < history.size by omega]

theorem modelByte_periodic (history : ByteArray) (off i : Nat)
    (_ho : 0 < off) (hh : off ≤ history.size) (hi : history.size - off ≤ i) :
    modelByte history off i =
      byteOf history[history.size - off + (i - (history.size - off)) % off]! := by
  by_cases old : i < history.size
  · have small : i - (history.size - off) < off := by omega
    rw [modelByte_old history off i old, Nat.mod_eq_of_lt small]
    congr 2
    omega
  · have decomp : i - (history.size - off) = (i - history.size) + off := by omega
    simp [modelByte, old, decomp]

theorem modelByte_transfer (history : ByteArray) (off source target : Nat)
    (ho : 0 < off) (hh : off ≤ history.size)
    (hf : history.size - off ≤ source) (ht : history.size - off ≤ target)
    (phase : (source - (history.size - off)) % off =
      (target - (history.size - off)) % off) :
    modelByte history off source = modelByte history off target := by
  rw [modelByte_periodic history off source ho hh hf,
    modelByte_periodic history off target ho hh ht, phase]

theorem modelByte_distance (history : ByteArray) (off source distance : Nat)
    (ho : 0 < off) (hh : off ≤ history.size)
    (hf : history.size - off ≤ source) (hd : distance % off = 0) :
    modelByte history off source = modelByte history off (source + distance) := by
  apply modelByte_transfer history off source (source + distance) ho hh hf (by omega)
  have he : source + distance - (history.size - off) =
      (source - (history.size - off)) + distance := by omega
  simp [he, Nat.add_mod, hd]

theorem prefix_mono {dst : Addr} {history : ByteArray} {off small large : Nat} {m : Mem}
    (h : Prefix dst history off large m) (hle : small ≤ large) :
    Prefix dst history off small m := by
  intro i hi
  exact h i (by omega)

theorem prefix_zero (dst : Addr) (history : ByteArray) (off : Nat) (m : Mem)
    (h : bytes m dst history.size = history) : Prefix dst history off 0 m := by
  intro i hi
  have hi : i < history.size := by omega
  have he := congrArg (fun b : ByteArray => b[i]!) h
  have memByte : (bytes m dst history.size)[i]! = UInt8.ofNat (m (ptr dst i)).toNat := by
    rw [getElem!_pos _ _ (by simpa using hi)]
    simp [bytes, ByteArray.getElem_eq_getElem_data]
  rw [memByte] at he
  rw [modelByte_old history off i hi, ← he]
  simp [byteOf]

theorem prefix_bytes (dst : Addr) (history : ByteArray) (off len : Nat) (m : Mem)
    (h : Prefix dst history off len m) :
    bytes m dst (history.size + len) = history ++ Lz4Spec.matchBytes history off len := by
  apply ByteArray.ext
  apply Array.ext
  · simp
  · intro i hi hj
    change (bytes m dst (history.size + len))[i] =
      (history ++ Lz4Spec.matchBytes history off len)[i]
    have hi : i < history.size + len := by simpa using hi
    have hb : (bytes m dst (history.size + len))[i] =
        UInt8.ofNat (m (ptr dst i)).toNat := by
      simp [bytes, ByteArray.getElem_eq_getElem_data]
    rw [hb, h i hi]
    by_cases old : i < history.size
    · rw [modelByte_old history off i old, ByteArray.getElem_append_left old]
      simp [byteOf, getElem!_pos history i old]
    · have hj : i - history.size < len := by omega
      rw [ByteArray.getElem_append_right (by omega)]
      rw [Lz4Spec.matchBytes_get history off len (i - history.size) hj]
      simp [modelByte, old, byteOf]

theorem prefix_store (dst : Addr) (history : ByteArray) (off written width : Nat)
    (m : Mem) (v : BitVec (8 * width))
    (hn : NoWrap dst (history.size + written + width))
    (h : Prefix dst history off written m)
    (hv : ∀ j, j < width → v.extractLsb' (8*j) 8 =
      modelByte history off (history.size + written + j)) :
    Prefix dst history off (written + width)
      (m.writeLE (ptr dst (history.size + written)) width v) := by
  intro i hi
  have bound : history.size + written + width < 2^64 := by
    unfold NoWrap at hn
    omega
  by_cases old : i < history.size + written
  · rw [Showcase.writeLE_frame]
    · exact h i old
    · intro j hj he
      have he : ptr dst i = ptr dst (history.size + written + j) := by
        simpa [ptr, BitVec.add_assoc, ← BitVec.ofNat_add] using he
      have := ptr_injective dst (by omega) (by omega) he
      omega
  · have hj : i - (history.size + written) < width := by omega
    have he : i = history.size + written + (i - (history.size + written)) := by omega
    have hp : ptr dst i = ptr (ptr dst (history.size + written))
        (i - (history.size + written)) := by rw [ptr_ptr, ← he]
    rw [hp, writeLE_byte _ _ _ _ (by omega) _ hj, hv _ hj, ← he]

/-- [observed] A whole load is initialized before the following store. This
permits overlap between successive transfers, but never within one transfer. -/
theorem prefix_transfer (dst : Addr) (history : ByteArray)
    (off written distance width : Nat) (m : Mem)
    (ho : 0 < off) (hh : off ≤ history.size)
    (hd : distance % off = 0) (hback : distance ≤ off + written)
    (hw : width ≤ distance)
    (hn : NoWrap dst (history.size + written + width))
    (h : Prefix dst history off written m) :
    Prefix dst history off (written + width)
      (m.writeLE (ptr dst (history.size + written)) width
        (m.readLE (ptr dst (history.size + written - distance)) width)) := by
  apply prefix_store dst history off written width m _ hn h
  intro j hj
  rw [Showcase.readLE_byte _ _ width j hj]
  change m (ptr (ptr dst (history.size + written - distance)) j) = _
  rw [ptr_ptr]
  rw [h _ (by omega)]
  have he : history.size + written - distance + j + distance =
      history.size + written + j := by omega
  have hp := modelByte_distance history off
    (history.size + written - distance + j) distance ho hh (by omega) hd
  simpa only [he] using hp

theorem prefix_transfer_eight (dst : Addr) (history : ByteArray)
    (off written distance : Nat) (m : Mem)
    (he : Split.EffectiveDistance off distance) (hh : off ≤ history.size)
    (hback : distance ≤ off + written)
    (hn : NoWrap dst (history.size + written + 8))
    (h : Prefix dst history off written m) :
    Prefix dst history off (written + 8)
      (m.writeLE (ptr dst (history.size + written)) 8
        (m.readLE (ptr dst (history.size + written - distance)) 8)) :=
  prefix_transfer dst history off written distance 8 m he.1 hh he.2.2 hback he.2.1 hn h

theorem prefix_transfer_original (dst : Addr) (history : ByteArray)
    (off written width : Nat) (m : Mem)
    (ho : 0 < off) (hh : off ≤ history.size) (hw : width ≤ off)
    (hn : NoWrap dst (history.size + written + width))
    (h : Prefix dst history off written m) :
    Prefix dst history off (written + width)
      (m.writeLE (ptr dst (history.size + written)) width
        (m.readLE (ptr dst (history.size + written - off)) width)) :=
  prefix_transfer dst history off written off width m ho hh (by simp) (by omega) hw hn h

end Lz4W.Paths.P
