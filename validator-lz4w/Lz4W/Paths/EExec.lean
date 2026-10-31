import Lz4W.Paths.EWords

/-! [inferred] Execution equations for scalar paths owned by E.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — expose guards and live registers.
-/
namespace Lz4W.Paths.E
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

@[simp] theorem readLE_one (m : Mem) (a : Addr) : m.readLE a 1 = m a := by
  simp only [Mem.readLE]
  exact BitVec.zero_width_append (0#0) (m a)

theorem exec_i19 (s : State) : exec i19 s =
    {(s.writeX 6 ((s.mem (s.x 0)).setWidth 64)).writeX 0 (s.x 0 + 1) true with pc := s.pc+4} := by
  simp [i19, execMemory, address, writeback, State.readX, Size.bytes]

private theorem nibble_byte : ∀ b : BitVec 8,
    ((0#32 ||| (b.setWidth 32).rotateRight 4 &&& 0xffffffff &&& 0x0fffffff).setWidth 64) =
      BitVec.ofNat 64 (b.toNat / 16) := by decide

theorem exec_i20 (s : State) (b : BitVec 8) (h : s.x 6 = b.setWidth 64) : exec i20 s =
    {s.writeX 7 (BitVec.ofNat 64 (b.toNat/16)) with pc := s.pc+4} := by
  have hm : decodeBitMasks .w32 false 31 4 false = some (0xffffffff, 0x0fffffff) := by decide
  simp [i20, execBitfield, show (Width.w32 == Width.x64) = false from rfl, hm,
    State.read, State.readX, State.write, Width.bits, h,
    BitVec.setWidth_setWidth_of_le, -BitVec.setWidth_and]
  exact ⟨congrArg (fun v => (s.writeX 7 v).x) (nibble_byte b),
    congrArg (fun v => (s.writeX 7 v).sp) (nibble_byte b),
    congrArg (fun v => (s.writeX 7 v).flags) (nibble_byte b),
    congrArg (fun v => (s.writeX 7 v).v) (nibble_byte b)⟩

/-- [observed] Subtraction of two nonwrapping cursors is mathematical distance. -/
theorem ptr_sub (base : Addr) (lo hi : Nat) (h : lo ≤ hi) (hh : hi < 2^64) :
    ptr base hi - ptr base lo = BitVec.ofNat 64 (hi-lo) := by
  apply BitVec.eq_of_toNat_eq
  simp only [ptr, BitVec.toNat_add, BitVec.toNat_sub, BitVec.toNat_ofNat]
  have hb := base.isLt
  omega

/-- [observed] Unsigned cursor comparisons reduce to offsets inside a nonwrapping region. -/
theorem ptr_le (base : Addr) (lo hi : Nat) (hl : base.toNat+lo < 2^64)
    (hh : base.toNat+hi < 2^64) : ptr base lo ≤ ptr base hi ↔ lo ≤ hi := by
  rw [BitVec.le_def, ptr_toNat base lo hl, ptr_toNat base hi hh]
  omega

theorem ptr_lt (base : Addr) (lo hi : Nat) (hl : base.toNat+lo < 2^64)
    (hh : base.toNat+hi < 2^64) : ptr base lo < ptr base hi ↔ lo < hi := by
  rw [BitVec.lt_def, ptr_toNat base lo hl, ptr_toNat base hi hh]
  omega

#print axioms exec_i19
#print axioms exec_i20
end Lz4W.Paths.E
