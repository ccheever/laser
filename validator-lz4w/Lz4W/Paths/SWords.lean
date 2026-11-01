import Lz4W.Paths.SInstructions

/-! [observed] Local execution and scalar helpers for slice S.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — exact words of the measured image.
-/
namespace Lz4W.Paths.S
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

abbrev execWords := Machine.execWords instr

abbrev WordsSafe (c : Context) :=
  Machine.WordsSafe instr (fun j s => j < 250 ∧ s.pc = pc c j ∧ AccessSafe c.args (instr j) s)

theorem words_segment (c : Context) (js : List Nat) (s : State)
    (hp : Placed c.base s.mem) (hs : WordsSafe c js s) :
    Segment c s (execWords js s) js.length :=
  Machine.words_segment instr id _ c js s
    (fun j _ _ hj => ⟨instr_spec j hj.1, hj.2.1, hj.2.2⟩) hp hs

@[simp] theorem pc_next (c : Context) (j : Nat) : pc c j + 4 = pc c (j+1) := by
  simp [pc, ptr, Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]

@[simp] theorem mask15 (n : Nat) : BitVec.ofNat 64 n &&& 15 = BitVec.ofNat 64 (n%16) := by
  change BitVec.ofNat 64 n &&& BitVec.ofNat 64 15 = _
  rw [← BitVec.ofNat_and]
  congr 1
  exact Nat.and_two_pow_sub_one_eq_mod n 4

end Lz4W.Paths.S
