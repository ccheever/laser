import Lz4W.Paths.PSeed
import Lz4W.Paths.PPattern

/-! [inferred] ISA bridges for the sequential scalar and vector transfers.
The loaded value is always drawn from the memory before its paired store.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — local word-copy helpers, awaiting hoisting.
-/
namespace Lz4W.Paths.P
open Validator Arm64 Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000

theorem scalar_transfer_memory (s : State) (size : Size) (hs : size ≠ .q)
    (loadOff storeOff : Addr) :
    (exec (.memory false size 12 2 (.offset storeOff))
      (exec (.memory true size 12 9 (.offset loadOff)) s)).mem =
      s.mem.writeLE (s.x 2 + storeOff) size.bytes
        (s.mem.readLE (s.x 9 + loadOff) size.bytes) := by
  rw [store_memory]
  have la := load_scalar s size 12 9 (.offset loadOff) hs (by decide) (Or.inl rfl)
  have addr : (address (exec (.memory true size 12 9 (.offset loadOff)) s)
      2 (.offset storeOff)).1 = s.x 2 + storeOff := by
    cases size <;> simp_all [exec_memory_eq, execMemory, address, writeback, State.readX, State.writeX, State.writeV]
  rw [addr, load_memory]
  congr 1
  unfold storeValue
  have he : (size == .q) = false := by cases size <;> simp_all
  rw [he]
  simp only [Bool.false_eq_true, ↓reduceIte, la]
  have addr : (address s 9 (.offset loadOff)).1 = s.x 9 + loadOff := by
    simp [address, State.readX]
  rw [addr]
  cases size <;> simp_all [Size.bytes, BitVec.setWidth_setWidth_of_le]

theorem scalar_post_transfer_memory (s : State) (size : Size) (hs : size ≠ .q) :
    (exec (.memory false size 12 2 (.post (BitVec.ofNat 64 size.bytes)))
      (exec (.memory true size 12 9 (.post (BitVec.ofNat 64 size.bytes))) s)).mem =
      s.mem.writeLE (s.x 2) size.bytes (s.mem.readLE (s.x 9) size.bytes) := by
  rw [store_memory]
  have la := load_scalar s size 12 9 (.post (BitVec.ofNat 64 size.bytes)) hs
    (by decide) (Or.inr (by decide))
  have addr : (address
      (exec (.memory true size 12 9 (.post (BitVec.ofNat 64 size.bytes))) s)
      2 (.post (BitVec.ofNat 64 size.bytes))).1 = s.x 2 := by
    cases size <;> simp_all [exec_memory_eq, execMemory, address, writeback, State.readX, State.writeX, State.writeV]
  rw [addr, load_memory]
  congr 1
  unfold storeValue
  have he : (size == .q) = false := by cases size <;> simp_all
  rw [he]
  simp only [Bool.false_eq_true, ↓reduceIte, la]
  have addr : (address s 9 (.post (BitVec.ofNat 64 size.bytes))).1 = s.x 9 := by
    simp [address, State.readX]
  rw [addr]
  cases size <;> simp_all [Size.bytes, BitVec.setWidth_setWidth_of_le]

theorem q_post_transfer_memory (s : State) (rt : Reg) :
    (exec (.memory false .q rt 2 (.post 16))
      (exec (.memory true .q rt 9 (.post 16)) s)).mem =
      s.mem.writeLE (s.x 2) 16 (s.mem.readLE (s.x 9) 16) := by
  rw [store_memory]
  have addr : (address (exec (.memory true .q rt 9 (.post 16)) s) 2 (.post 16)).1 = s.x 2 := by
    simp [exec_memory_eq, execMemory, address, writeback, State.readX, State.writeX, State.writeV]
  rw [addr, load_memory]
  congr 1
  simp only [storeValue, ↓reduceIte, load_q, BitVec.setWidth_eq]
  simp [address, State.readX, Size.bytes]

theorem scalar_post_prefix (dst : Addr) (history : ByteArray)
    (off written distance : Nat) (s : State) (size : Size) (hs : size ≠ .q)
    (ho : 0 < off) (hh : off ≤ history.size)
    (hd : distance % off = 0) (hback : distance ≤ off + written)
    (hw : size.bytes ≤ distance)
    (hn : NoWrap dst (history.size + written + size.bytes))
    (h : Prefix dst history off written s.mem)
    (h2 : s.x 2 = ptr dst (history.size + written))
    (h9 : s.x 9 = ptr dst (history.size + written - distance)) :
    Prefix dst history off (written + size.bytes)
      (exec (.memory false size 12 2 (.post (BitVec.ofNat 64 size.bytes)))
        (exec (.memory true size 12 9 (.post (BitVec.ofNat 64 size.bytes))) s)).mem := by
  rw [scalar_post_transfer_memory s size hs, h2, h9]
  exact prefix_transfer dst history off written distance size.bytes s.mem ho hh hd hback hw hn h

theorem q_post_prefix (dst : Addr) (history : ByteArray)
    (off written distance : Nat) (s : State) (rt : Reg)
    (ho : 0 < off) (hh : off ≤ history.size)
    (hd : distance % off = 0) (hback : distance ≤ off + written) (hw : 16 ≤ distance)
    (hn : NoWrap dst (history.size + written + 16))
    (h : Prefix dst history off written s.mem)
    (h2 : s.x 2 = ptr dst (history.size + written))
    (h9 : s.x 9 = ptr dst (history.size + written - distance)) :
    Prefix dst history off (written + 16)
      (exec (.memory false .q rt 2 (.post 16))
        (exec (.memory true .q rt 9 (.post 16)) s)).mem := by
  rw [q_post_transfer_memory, h2, h9]
  exact prefix_transfer dst history off written distance 16 s.mem ho hh hd hback hw hn h

end Lz4W.Paths.P
