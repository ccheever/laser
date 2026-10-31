import Lz4W.Machine.Frame
import Validator.Lower.FragmentV1.Memory

/-! [inferred] Scalar and Q transfers expose the memory snapshot of each load.
Sequential loads therefore see preceding stores, including overlapping matches.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — unaligned 1/2/4/8/16-byte transfers and exact tails.
-/
namespace Lz4W.Machine
open Validator Arm64
set_option backward.isDefEq.respectTransparency false

@[simp] theorem address_offset (s : State) (rn : Reg) (off : Addr) :
    address s rn (.offset off) = (s.readX rn true + off, none) := rfl
@[simp] theorem address_register (s : State) (rn rm : Reg) (ext : Extend) (amount : Nat) :
    address s rn (.reg rm ext amount) =
      (s.readX rn true + (extend ext (s.readX rm) <<< amount), none) := rfl
@[simp] theorem address_pre (s : State) (rn : Reg) (off : Addr) :
    address s rn (.pre off) = (s.readX rn true + off, some (s.readX rn true + off)) := rfl
@[simp] theorem address_post (s : State) (rn : Reg) (off : Addr) :
    address s rn (.post off) = (s.readX rn true, some (s.readX rn true + off)) := rfl

@[simp] theorem writeX_mem (s : State) (r : Reg) (v : Addr) (sp : Bool) :
    (s.writeX r v sp).mem = s.mem := by
  unfold State.writeX
  split <;> first | rfl | (split <;> rfl)

@[simp] theorem writeback_mem (s : State) (r : Reg) (wb : Option Addr) :
    (writeback s r wb).mem = s.mem := by cases wb <;> simp [writeback]

@[simp] theorem readX_writeX_same (s : State) (r : Reg) (v : Addr) (sp : Bool)
    (hr : r.toNat < 31) : (s.writeX r v sp).readX r = v := by
  simp [State.writeX, State.readX, hr]

theorem readX_writeX_other (s : State) (r d : Reg) (v : Addr) (sp : Bool)
    (hr : r.toNat < 31) (hd : r ≠ d) : (s.writeX d v sp).readX r = s.readX r := by
  have hne : r.toNat ≠ d.toNat := fun h => hd (BitVec.eq_of_toNat_eq h)
  unfold State.writeX
  split <;> simp [State.readX, hr, hne]
  split <;> rfl

theorem readX_writeback (s : State) (r rn : Reg) (wb : Option Addr)
    (hr : r.toNat < 31) (hw : wb = none ∨ r ≠ rn) :
    (writeback s rn wb).readX r = s.readX r := by
  cases wb with
  | none => rfl
  | some v =>
    apply readX_writeX_other s r rn v true hr
    exact hw.resolve_left (by simp)

@[simp] theorem readV_writeback (s : State) (r rn : Reg) (wb : Option Addr) :
    (writeback s rn wb).readV r = s.readV r := by
  cases wb <;> simp [writeback, State.writeX, State.readV]
  split <;> first | rfl | (split <;> rfl)

theorem writeLE_byte (m : Mem) (a : Addr) (n : Nat) (v : BitVec (8*n))
    (hn : n ≤ 2^64) (i : Nat) (hi : i < n) :
    (m.writeLE a n v) (ptr a i) = v.extractLsb' (8*i) 8 := by
  change (m.writeLE a n v) (a + BitVec.ofNat 64 i) = _
  rw [← Showcase.readLE_byte (m.writeLE a n v) a n i hi,
    Lower.FragmentV1.readLE_writeLE m a n v hn]

theorem writeLE_capacity (a : Args) (s : State) (p : Addr) (n : Nat) (v : BitVec (8*n))
    (h : ∀ i, i < n → Contains a.dst a.cap (ptr p i)) :
    MemoryFrame a s {s with mem := s.mem.writeLE p n v} := by
  intro x hx
  apply Showcase.writeLE_frame
  intro i hi he
  exact hx (he ▸ h i hi)

@[simp] theorem exec_memory_eq (s : State) (load : Bool) (size : Size)
    (rt rn : Reg) (mode : Address) :
    exec (.memory load size rt rn mode) s =
      {execMemory s load size rt rn mode with pc := s.pc+4} := rfl

@[simp] theorem exec_pair_eq (s : State) (load : Bool) (w : Width)
    (rt rt2 rn : Reg) (mode : Address) :
    exec (.pair load w rt rt2 rn mode) s =
      {execPair s load w rt rt2 rn mode with pc := s.pc+4} := rfl

theorem load_scalar (s : State) (size : Size) (rt rn : Reg) (mode : Address)
    (hs : size ≠ .q) (ht : rt.toNat < 31)
    (hw : (address s rn mode).2 = none ∨ rt ≠ rn) :
    (exec (.memory true size rt rn mode) s).readX rt =
      (s.mem.readLE (address s rn mode).1 size.bytes).setWidth 64 := by
  have hsq : (size == .q) = false := by cases size <;> simp_all
  simp only [exec_memory_eq, execMemory, ite_true, hsq, Bool.false_eq_true, ite_false]
  change (writeback _ rn (address s rn mode).2).readX rt = _
  rw [readX_writeback _ _ _ _ ht hw, readX_writeX_same _ _ _ _ ht]

theorem load_scalar_byte (s : State) (size : Size) (rt rn : Reg) (mode : Address)
    (hs : size ≠ .q) (ht : rt.toNat < 31)
    (hw : (address s rn mode).2 = none ∨ rt ≠ rn) (i : Nat) (hi : i < size.bytes) :
    ((exec (.memory true size rt rn mode) s).readX rt).extractLsb' (8*i) 8 =
      s.mem (ptr (address s rn mode).1 i) := by
  rw [load_scalar s size rt rn mode hs ht hw,
    BitVec.extractLsb'_setWidth_of_le (by cases size <;> simp_all [Size.bytes] <;> omega)]
  exact Showcase.readLE_byte _ _ _ _ hi

theorem load_q (s : State) (rt rn : Reg) (mode : Address) :
    (exec (.memory true .q rt rn mode) s).readV rt =
      s.mem.readLE (address s rn mode).1 16 := by
  simp only [exec_memory_eq, execMemory, ite_true]
  change (writeback (s.writeV rt _) rn _).readV rt = _
  rw [readV_writeback]
  simp [State.readV, State.writeV]

theorem load_q_byte (s : State) (rt rn : Reg) (mode : Address)
    (i : Nat) (hi : i < 16) :
    Showcase.lane ((exec (.memory true .q rt rn mode) s).readV rt) i =
      s.mem (ptr (address s rn mode).1 i) := by
  rw [load_q]
  exact Showcase.lane_load _ _ i hi

theorem load_memory (s : State) (size : Size) (rt rn : Reg) (mode : Address) :
    (exec (.memory true size rt rn mode) s).mem = s.mem := by
  simp only [exec_memory_eq, execMemory, ite_true, writeback_mem]
  split <;> simp [State.writeV]

def storeValue (s : State) (size : Size) (rt : Reg) : BitVec (8*size.bytes) :=
  (if size == .q then s.readV rt else (s.readX rt).setWidth 128).setWidth (8*size.bytes)

@[simp] theorem store_memory (s : State) (size : Size) (rt rn : Reg) (mode : Address) :
    (exec (.memory false size rt rn mode) s).mem =
      s.mem.writeLE (address s rn mode).1 size.bytes (storeValue s size rt) := by
  simp [execMemory, storeValue]

theorem store_byte (s : State) (size : Size) (rt rn : Reg) (mode : Address)
    (i : Nat) (hi : i < size.bytes) :
    (exec (.memory false size rt rn mode) s).mem (ptr (address s rn mode).1 i) =
      (storeValue s size rt).extractLsb' (8*i) 8 := by
  rw [store_memory]
  exact writeLE_byte _ _ _ _ (by cases size <;> decide) i hi

theorem store_scalar_byte (s : State) (size : Size) (rt rn : Reg) (mode : Address)
    (hs : size ≠ .q) (i : Nat) (hi : i < size.bytes) :
    (exec (.memory false size rt rn mode) s).mem (ptr (address s rn mode).1 i) =
      (s.readX rt).extractLsb' (8*i) 8 := by
  rw [store_byte s size rt rn mode i hi]
  unfold storeValue
  have hsq : (size == .q) = false := by cases size <;> simp_all
  rw [hsq]
  simp only [Bool.false_eq_true, ite_false]
  rw [BitVec.extractLsb'_setWidth_of_le (by omega),
    BitVec.extractLsb'_setWidth_of_le (by cases size <;> simp_all [Size.bytes] <;> omega)]

theorem store_q_byte (s : State) (rt rn : Reg) (mode : Address)
    (i : Nat) (hi : i < 16) :
    (exec (.memory false .q rt rn mode) s).mem (ptr (address s rn mode).1 i) =
      Showcase.lane (s.readV rt) i := by
  simpa [storeValue, Size.bytes, Showcase.lane] using store_byte s .q rt rn mode i hi

theorem store_frame (s : State) (size : Size) (rt rn : Reg) (mode : Address) (x : Addr)
    (h : ∀ i, i < size.bytes → x ≠ ptr (address s rn mode).1 i) :
    (exec (.memory false size rt rn mode) s).mem x = s.mem x := by
  rw [store_memory]
  exact Showcase.writeLE_frame _ _ _ _ _ h

@[simp] theorem pair_store_memory (s : State) (w : Width) (rt rt2 rn : Reg) (mode : Address) :
    (exec (.pair false w rt rt2 rn mode) s).mem =
      (s.mem.writeLE (address s rn mode).1 (w.bits/8) ((s.readX rt).setWidth (8*(w.bits/8)))).writeLE
        (ptr (address s rn mode).1 (w.bits/8)) (w.bits/8) ((s.readX rt2).setWidth (8*(w.bits/8))) := by
  simp [execPair, ptr]

theorem pair_store_frame (s : State) (w : Width) (rt rt2 rn : Reg) (mode : Address) (x : Addr)
    (h : ∀ i, i < 2*(w.bits/8) → x ≠ ptr (address s rn mode).1 i) :
    (exec (.pair false w rt rt2 rn mode) s).mem x = s.mem x := by
  rw [pair_store_memory, Showcase.writeLE_frame, Showcase.writeLE_frame]
  · intro i hi; exact h i (by omega)
  · intro i hi
    change x ≠ ptr (ptr (address s rn mode).1 (w.bits/8)) i
    rw [ptr_ptr]
    exact h (w.bits/8+i) (by omega)

theorem pair_load_memory (s : State) (w : Width) (rt rt2 rn : Reg) (mode : Address) :
    (exec (.pair true w rt rt2 rn mode) s).mem = s.mem := by simp [execPair]

theorem pair_load_first (s : State) (w : Width) (rt rt2 rn : Reg) (mode : Address)
    (ht : rt.toNat < 31) (hne : rt ≠ rt2)
    (hw : (address s rn mode).2 = none ∨ rt ≠ rn) :
    (exec (.pair true w rt rt2 rn mode) s).readX rt =
      (s.mem.readLE (address s rn mode).1 (w.bits/8)).setWidth 64 := by
  simp only [exec_pair_eq, execPair, ite_true]
  change (writeback _ rn (address s rn mode).2).readX rt = _
  rw [readX_writeback _ _ _ _ ht hw, readX_writeX_other _ _ _ _ _ ht hne,
    readX_writeX_same _ _ _ _ ht]

theorem pair_load_second (s : State) (w : Width) (rt rt2 rn : Reg) (mode : Address)
    (ht : rt2.toNat < 31) (hw : (address s rn mode).2 = none ∨ rt2 ≠ rn) :
    (exec (.pair true w rt rt2 rn mode) s).readX rt2 =
      (s.mem.readLE (ptr (address s rn mode).1 (w.bits/8)) (w.bits/8)).setWidth 64 := by
  simp only [exec_pair_eq, execPair, ite_true]
  change (writeback _ rn (address s rn mode).2).readX rt2 = _
  rw [readX_writeback _ _ _ _ ht hw, readX_writeX_same _ _ _ _ ht]
  rfl

theorem pair_load_first_byte (s : State) (w : Width) (rt rt2 rn : Reg) (mode : Address)
    (ht : rt.toNat < 31) (hne : rt ≠ rt2)
    (hw : (address s rn mode).2 = none ∨ rt ≠ rn) (i : Nat) (hi : i < w.bits/8) :
    ((exec (.pair true w rt rt2 rn mode) s).readX rt).extractLsb' (8*i) 8 =
      s.mem (ptr (address s rn mode).1 i) := by
  rw [pair_load_first s w rt rt2 rn mode ht hne hw,
    BitVec.extractLsb'_setWidth_of_le (by cases w <;> simp_all [Width.bits] <;> omega)]
  exact Showcase.readLE_byte _ _ _ i hi

theorem pair_load_second_byte (s : State) (w : Width) (rt rt2 rn : Reg) (mode : Address)
    (ht : rt2.toNat < 31) (hw : (address s rn mode).2 = none ∨ rt2 ≠ rn)
    (i : Nat) (hi : i < w.bits/8) :
    ((exec (.pair true w rt rt2 rn mode) s).readX rt2).extractLsb' (8*i) 8 =
      s.mem (ptr (address s rn mode).1 (w.bits/8+i)) := by
  rw [pair_load_second s w rt rt2 rn mode ht hw,
    BitVec.extractLsb'_setWidth_of_le (by cases w <;> simp_all [Width.bits] <;> omega)]
  simpa only [ptr, BitVec.ofNat_add, BitVec.add_assoc] using
    Showcase.readLE_byte s.mem (ptr (address s rn mode).1 (w.bits/8)) _ i hi

theorem pair_store_first_byte (s : State) (w : Width) (rt rt2 rn : Reg) (mode : Address)
    (i : Nat) (hi : i < w.bits/8) :
    (exec (.pair false w rt rt2 rn mode) s).mem (ptr (address s rn mode).1 i) =
      (s.readX rt).extractLsb' (8*i) 8 := by
  have hn : w.bits/8 ≤ 8 := by cases w <;> decide
  rw [pair_store_memory, Showcase.writeLE_frame]
  · rw [writeLE_byte _ _ _ _ (by omega) i hi,
      BitVec.extractLsb'_setWidth_of_le (by omega)]
  · intro j hj he
    change ptr (address s rn mode).1 i = ptr (ptr (address s rn mode).1 (w.bits/8)) j at he
    rw [ptr_ptr] at he
    have := ptr_injective (address s rn mode).1 (by omega) (by omega) he
    omega

theorem pair_store_second_byte (s : State) (w : Width) (rt rt2 rn : Reg) (mode : Address)
    (i : Nat) (hi : i < w.bits/8) :
    (exec (.pair false w rt rt2 rn mode) s).mem (ptr (address s rn mode).1 (w.bits/8+i)) =
      (s.readX rt2).extractLsb' (8*i) 8 := by
  rw [pair_store_memory, ← ptr_ptr, writeLE_byte _ _ _ _ (by cases w <;> decide) i hi,
    BitVec.extractLsb'_setWidth_of_le (by omega)]

theorem memory_post_base (s : State) (load : Bool) (size : Size) (rt rn : Reg) (off : Addr)
    (hn : rn.toNat < 31) :
    (exec (.memory load size rt rn (.post off)) s).readX rn = s.readX rn true + off := by
  simp only [exec_memory_eq, execMemory, address_post, writeback]
  change (State.writeX _ rn _ true).readX rn = _
  exact readX_writeX_same _ _ _ _ hn

end Lz4W.Machine
