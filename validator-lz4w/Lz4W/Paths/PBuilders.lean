import Lz4W.Paths.PWords

/-! [inferred] Symbolic execution of the three pattern builders and the
phase-preserving seed, separately from instruction fetching and loop control.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — exact small-copy builder words.
-/
namespace Lz4W.Paths.P
open Validator Arm64 Machine
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000

theorem execWords_append (xs ys : List Nat) (s : State) :
    execWords (xs ++ ys) s = execWords ys (execWords xs s) := by
  induction xs generalizing s with
  | nil => rfl
  | cons x xs ih => exact ih (exec (pword x) s)

theorem pattern1_builder (s : State) :
    (execWords [188,189,190] s).v 0 = pattern1 (s.mem.readLE (s.x 9) 1) ∧
      (execWords [188,189,190] s).mem = s.mem ∧
      (execWords [188,189,190] s).pc = s.pc + 52 := by
  simp +decide [execWords, pword, Size.bytes, execMemory, address, writeback,
    execVecDup, State.readX, State.writeX, State.readV, State.writeV, pattern1,
    BitVec.setWidth_setWidth_of_le, BitVec.add_assoc]

theorem pattern2_builder (s : State) :
    (execWords [191,192,193,194,195,196] s).v 0 = pattern2 (s.mem.readLE (s.x 9) 2) ∧
      (execWords [191,192,193,194,195,196] s).mem = s.mem ∧
      (execWords [191,192,193,194,195,196] s).pc = s.pc + 40 := by
  simp +decide [execWords, pword, Size.bytes, execMemory, address, writeback,
    execLogical, operand, shift, State.read, State.write, Width.bits,
    State.readX, State.writeX, State.readV, State.writeV,
    BitVec.setWidth_setWidth_of_le, BitVec.add_assoc,
    insert_halves, pattern2, repeat2Word] <;> rfl

theorem pattern4_builder (s : State) :
    (execWords [197,198,199,200] s).v 0 = pattern4 (s.mem.readLE (s.x 9) 4) ∧
      (execWords [197,198,199,200] s).mem = s.mem ∧
      (execWords [197,198,199,200] s).pc = s.pc + 16 := by
  simp +decide [execWords, pword, Size.bytes, execMemory, address, writeback,
    execLogical, operand, shift, State.read, State.write, Width.bits,
    State.readX, State.writeX, State.readV, State.writeV,
    BitVec.setWidth_setWidth_of_le, BitVec.add_assoc,
    insert_halves, pattern4, repeat4Word] <;> rfl

theorem seed_first_four_machine (s : State) (dst : Addr) (start off : Nat)
    (h2 : s.x 2 = ptr dst start) (h9 : s.x 9 = ptr dst (start - off)) :
    (execWords [163,164,165,166,167,168,169,170] s).mem =
      seedFirstFour s.mem dst start off := by
  simp +decide [execWords, pword, Size.bytes, execMemory, address, writeback,
    State.readX, State.writeX, Size.bytes, h2, h9, seedFirstFour, transfer,
    BitVec.setWidth_setWidth_of_le, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]

def seedControl : List Nat := [171,172,173,174,175,176,177,178,179,180,181,182]

theorem seed_control_machine (s : State) (dst : Addr) (start off : Nat)
    (ho : off = 3 ∨ off = 5 ∨ off = 6 ∨ off = 7)
    (h2 : s.x 2 = ptr dst start) (h9 : s.x 9 = ptr dst (start - off))
    (h8 : s.x 8 = BitVec.ofNat 64 off) :
    (execWords seedControl s).mem =
      transfer s.mem dst (start - off + seedLoadAdjust off) (start + 4) 4 ∧
      (execWords seedControl s).x 2 = ptr dst (start + 8) ∧
      (execWords seedControl s).x 9 = ptr dst (start - off + seedReadAdjust off) ∧
      (execWords seedControl s).pc = s.pc + 48 := by
  rcases ho with rfl | rfl | rfl | rfl <;>
    simp +decide [seedControl, execWords, pword, execMemory, address, writeback,
      State.readX, State.writeX, State.read, State.write, Width.bits,
      execAdd, operand, shift, execMoveWide, condition,
      Lower.sub_value, Lower.add_value, Lower.Utf8Layer.sub_zero32,
      h2, h9, h8, seedLoadAdjust, seedReadAdjust, transfer, Size.bytes, extend,
      addWithCarry, BitVec.setWidth_setWidth_of_le, ptr, BitVec.add_assoc, ← BitVec.ofNat_add] <;>
    simp +decide (disch := decide) [BitVec.setWidth_add, BitVec.setWidth_setWidth_of_le,
      BitVec.add_assoc, ← BitVec.ofNat_add]

def seedWords : List Nat := [163,164,165,166,167,168,169,170] ++ seedControl

theorem seed_machine (s : State) (dst : Addr) (history : ByteArray) (off : Nat)
    (ho : off = 3 ∨ off = 5 ∨ off = 6 ∨ off = 7) (hh : off ≤ history.size)
    (hn : NoWrap dst (history.size + 8)) (h : Prefix dst history off 0 s.mem)
    (h2 : s.x 2 = ptr dst history.size) (h9 : s.x 9 = ptr dst (history.size - off))
    (h8 : s.x 8 = BitVec.ofNat 64 off) :
    Prefix dst history off 8 (execWords seedWords s).mem ∧
      (execWords seedWords s).x 2 = ptr dst (history.size + 8) ∧
      (execWords seedWords s).x 9 = ptr dst (history.size + 8 - Split.seedDistance off) ∧
      (execWords seedWords s).pc = s.pc + 80 := by
  let u := execWords [163,164,165,166,167,168,169,170] s
  have live : u.x 2 = s.x 2 ∧ u.x 9 = s.x 9 ∧ u.x 8 = s.x 8 ∧ u.pc = s.pc + 32 := by
    simp +decide [u, execWords, pword, execMemory, address, writeback,
      State.readX, State.writeX, BitVec.add_assoc]
  have ctl := seed_control_machine u dst history.size off ho
    (live.1.trans h2) (live.2.1.trans h9) (live.2.2.1.trans h8)
  rw [seedWords, execWords_append]
  change Prefix dst history off 8 (execWords seedControl u).mem ∧ _
  refine ⟨?_, ctl.2.1, ?_, ?_⟩
  · rw [ctl.1]
    have hm := seed_first_four_machine s dst history.size off h2 h9
    change u.mem = _ at hm
    rw [hm]
    exact seed_prefix dst history off s.mem ho hh hn h
  · rw [ctl.2.2.1, (seed_read_phase history.size off ho hh).1]
  · rw [ctl.2.2.2, live.2.2.2]
    simp +decide [BitVec.add_assoc]

end Lz4W.Paths.P
