import Lz4W.Paths.PStrategies

/-! [inferred] Every seed access stays inside destination capacity. Logical
initialization is established separately by `seed_machine` and `seed_prefix`.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — exact seed footprints.
-/
namespace Lz4W.Paths.P
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 6000000

theorem seed_segment (c : Context) (s : State) (start off : Nat)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c 163)
    (ho : off = 3 ∨ off = 5 ∨ off = 6 ∨ off = 7) (hh : off ≤ start)
    (hc : start + 8 ≤ c.args.cap)
    (h2 : s.x 2 = ptr c.args.dst start) (h9 : s.x 9 = ptr c.args.dst (start - off))
    (h8 : s.x 8 = BitVec.ofNat 64 off) :
    Segment c s (execWords seedWords s) 20 := by
  have access (i : Nat) (hi : i < start + 8) : Contains c.args.dst c.args.cap (ptr c.args.dst i) :=
    contains_ptr c.args.dst c.args.cap i c.contract.dstNoWrap (by omega)
  have trace : WordTrace c seedWords s := by
    rcases ho with rfl | rfl | rfl | rfl
    all_goals
      simp +decide [seedWords, seedControl, WordTrace, Machine.WordsSafe, and_assoc, pword, AccessSafe, accesses,
        execMemory, address, writeback, execAdd, execMoveWide, operand, shift, extend,
        State.read, State.write, Width.bits, State.readX, State.writeX, Size.bytes,
        hpc, h2, h9, h8, condition, addWithCarry,
        BitVec.setWidth_setWidth_of_le, BitVec.setWidth_add,
        pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
      all_goals
        repeat' first | (apply access; omega) | apply And.intro | apply Or.inr | intro j hj
  exact segment_execWords c seedWords s hp trace

end Lz4W.Paths.P
