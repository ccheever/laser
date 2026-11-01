import Lz4W.Paths.LPrologue

/-! [inferred] A compact state equation keeps literal-margin elaboration local.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — choose wild32 or exact copy.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 800000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def marginFlags (s : State) : Flags :=
  if condition (cmpFlags (s.x 12-s.x 7) 31) 8#4 then
    cmpFlags (s.x 13-s.x 7) 31 else flagsOfBits 0

def marginState (s : State) : State :=
  let u := (((s.writeX 11 (s.x 0+s.x 7)).writeX 10 (s.x 2+s.x 7)).writeX
    12 (s.x 12-s.x 7)).writeX 13 (s.x 13-s.x 7)
  {u with flags := marginFlags s,
          pc := if condition (marginFlags s) 9#4 then s.pc+64 else s.pc+28}

theorem margins_eq (s : State) : execute [70,71,72,73,74,75,76] s = marginState s := by
  simp only [execute, Machine.execWords,word_70,word_71,word_72,word_73,word_74,word_75,word_76,
    exec_add,exec_sub,exec_cmp,exec_ccmp,Lower.exec_branchCond]
  simp [marginState,marginFlags,operandSP,operand,shift,State.read,State.readX,State.writeX,
    Width.bits,Fin.instOfNat,Fin.ofNat,BitVec.add_assoc]

theorem marginFlags_test (s : State) (input output len : Nat)
    (hi : s.x 12 = BitVec.ofNat 64 input) (ho : s.x 13 = BitVec.ofNat 64 output)
    (hl : s.x 7 = BitVec.ofNat 64 len) (hbi : input < 2^64) (hbo : output < 2^64)
    (hli : len ≤ input) (hlo : len ≤ output) :
    condition (marginFlags s) 9#4 = decide (¬(len+32 ≤ input ∧ len+32 ≤ output)) := by
  have hbl : len < 2^64 := by omega
  have hri : input-len < 2^64 := by omega
  have hro : output-len < 2^64 := by omega
  simp only [marginFlags,hi,ho,hl,
    BitVec.ofNat_sub_ofNat_of_le (w := 64) input len hbl hli,
    BitVec.ofNat_sub_ofNat_of_le (w := 64) output len hbl hlo,Machine.cmp_hi]
  simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt hri,
    show (31 : Addr).toNat = 31 from rfl]
  by_cases hin : 31 < input-len
  · simp only [hin,decide_true,↓reduceIte,Machine.cmp_ls]
    simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt hro,
      show (31 : Addr).toNat = 31 from rfl]
    apply Bool.eq_iff_iff.mpr
    simp only [decide_eq_true_eq]
    omega
  · simp only [hin,decide_false,↓reduceIte]
    change true = _
    symm
    exact decide_eq_true (by omega)

end Lz4W.Paths.L
