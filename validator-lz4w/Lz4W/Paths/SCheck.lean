import Lz4W.Paths.SExec

/-! [observed] The shortcut's checked offset and its long/small departures.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — checked offset before the shortcut copy.
-/
namespace Lz4W.Paths.S
open Validator Arm64 Machine Split
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 3000000
set_option linter.unusedSimpArgs false

@[simp] theorem exec_condCompare (s : State) (w : Width) (sub : Bool) (rn : Reg)
    (rhs : Operand) (cond nzcv : BitVec 4) :
    exec (.condCompare w sub rn rhs cond nzcv) s =
      {s with flags := if condition s.flags cond then
        (addWithCarry (s.read w rn) (if sub then ~~~(operand s w rhs) else operand s w rhs) sub).2
        else flagsOfBits nzcv, pc := s.pc+4} := rfl

@[simp] theorem condition_zero (f : Flags) : condition f 0 = f.z := rfl
@[simp] theorem condition_three (f : Flags) : condition f 3 = !f.c := rfl

abbrev guardWords : List Nat := [32,33,34]
def guardExec (s : State) : State := execWords guardWords s

theorem guard_unchanged (s : State) : (guardExec s).x = s.x ∧ (guardExec s).mem = s.mem := by
  unfold guardExec guardWords
  s_effect

theorem guard_pc (s : State) (off out : Nat) (h8 : s.x 8 = BitVec.ofNat 64 off)
    (h12 : s.x 12 = BitVec.ofNat 64 out) (ho : off < 2^64) (hout : out < 2^64) :
    (guardExec s).pc = if off = 0 ∨ out < off then s.pc+808 else s.pc+12 := by
  have effect : (guardExec s).pc =
      if (if condition (addWithCarry (s.x 8) (~~~(s.x 12)) true).2 (9#4) then
        (addWithCarry (s.x 8) (~~~(0#64)) true).2 else flagsOfBits (4#4)).z
      then s.pc+808 else s.pc+12 := by
    unfold guardExec guardWords
    s_effect
    rfl
  rw [effect]
  have hls : condition (addWithCarry (s.x 8) (~~~(s.x 12)) true).2 (9#4) = decide (off ≤ out) := by
    have hb : condition (addWithCarry (s.x 8) (~~~(s.x 12)) true).2 (9#4) = decide (s.x 8 ≤ s.x 12) :=
      Lower.condition_sub .ls (s.x 8) (s.x 12)
    rw [hb]
    simp [h8, h12, BitVec.le_def, BitVec.toNat_ofNat, Nat.mod_eq_of_lt ho,
      Nat.mod_eq_of_lt hout]
  rw [hls]
  by_cases hh : off ≤ out
  · simp only [hh, decide_true, ite_true, sub_z]
    have hz : (s.x 8 == (0#64)) = decide (off = 0) := by
      apply Bool.eq_iff_iff.mpr
      simp only [beq_iff_eq, decide_eq_true_eq]
      rw [h8, ← BitVec.toNat_inj]
      simp only [BitVec.toNat_ofNat, BitVec.toNat_zero, Nat.mod_eq_of_lt ho]
    rw [hz]
    by_cases he : off = 0 <;> simp [he, Nat.not_lt_of_ge hh]
  · have ht : out < off := by omega
    simp only [hh, decide_false, ite_false]
    simp [flagsOfBits, ht]

abbrev setupWords : List Nat := [35,36,37,38,39]
def setupExec (s : State) : State := execWords setupWords s

theorem setup_mem (s : State) : (setupExec s).mem = s.mem := by
  unfold setupExec setupWords
  s_effect

theorem setup_regs (s : State) :
    (setupExec s).x 9 = s.x 2 - s.x 8 ∧
    (setupExec s).x 7 = s.x 6 &&& 15 ∧
    (setupExec s).x 5 = s.x 2 ∧
    (∀ r : Fin 31, r ≠ 5 → r ≠ 7 → r ≠ 9 → (setupExec s).x r = s.x r) := by
  refine ⟨?_, ?_, ?_, ?_⟩
  · unfold setupExec setupWords; s_effect <;> rfl
  · unfold setupExec setupWords; s_effect <;> rfl
  · unfold setupExec setupWords; s_effect
    intro hn; exact False.elim (hn rfl)
  · intro r h5 h7 h9
    have hr5 : r.val ≠ 5 := fun he => h5 (Fin.ext he)
    have hr7 : r.val ≠ 7 := fun he => h7 (Fin.ext he)
    have hr9 : r.val ≠ 9 := fun he => h9 (Fin.ext he)
    unfold setupExec setupWords
    s_effect
    simp_all

theorem eq7_pc (s : State) :
    (exec (instr 39) (exec (instr 38) s)).pc =
      if ((s.x 7).setWidth 32 == (15#32)) then s.pc+340 else s.pc+8 := by
  have hf : (exec (instr 38) s).flags =
      (addWithCarry ((s.x 7).setWidth 32) (~~~(15#32)) true).2 := by
    rw [instr_38]; rfl
  have hp : (exec (instr 38) s).pc = s.pc+4 := by rw [instr_38]; rfl
  rw [instr_39, Lower.exec_branchCond, hf, hp]
  rw [condition_zero, sub_z]
  simp only [BitVec.add_assoc]
  rfl

theorem setup_pc (s : State) (token : Nat) (h6 : s.x 6 = BitVec.ofNat 64 token) :
    (setupExec s).pc = if token%16 = 15 then s.pc+352 else s.pc+20 := by
  let u := execWords [35,36,37] s
  have hu7 : u.x 7 = s.x 6 &&& (15#64) := by
    dsimp only [u]
    s_effect
    rfl
  have hup : u.pc = s.pc+12 := by dsimp only [u]; s_effect
  change (exec (instr 39) (exec (instr 38) u)).pc = _
  rw [eq7_pc, hu7, hup]
  have hm : s.x 6 &&& (15#64) = BitVec.ofNat 64 (token%16) := by
    rw [h6]
    exact mask15 token
  rw [hm, BitVec.setWidth_ofNat_of_le (by decide)]
  have hz : (BitVec.ofNat 32 (token%16) == (15#32)) = decide (token%16 = 15) := by
    apply Bool.eq_iff_iff.mpr
    simp only [beq_iff_eq, decide_eq_true_eq, ← BitVec.toNat_inj, BitVec.toNat_ofNat]
    have := Nat.mod_lt token (by decide : 0 < 16)
    omega
  rw [hz]
  by_cases ht : token%16 = 15 <;> simp [ht, BitVec.add_assoc]

abbrev shortWords : List Nat := [40,41,42,43]
def shortExec (s : State) : State := execWords shortWords s

theorem short_mem (s : State) : (shortExec s).mem = s.mem := by
  unfold shortExec shortWords
  s_effect

theorem short_regs (s : State) :
    (shortExec s).x 7 = s.x 7 + 4 ∧
    (shortExec s).x 10 = s.x 2 + (s.x 7+4) ∧
    (∀ r : Fin 31, r ≠ 7 → r ≠ 10 → (shortExec s).x r = s.x r) := by
  refine ⟨?_, ?_, ?_⟩
  · unfold shortExec shortWords; s_effect <;> rfl
  · unfold shortExec shortWords; s_effect
    intro hn; exact False.elim (hn rfl)
  · intro r h7 h10
    have hr7 : r.val ≠ 7 := fun he => h7 (Fin.ext he)
    have hr10 : r.val ≠ 10 := fun he => h10 (Fin.ext he)
    unfold shortExec shortWords
    s_effect
    simp_all

theorem lo8_pc (s : State) :
    (exec (instr 43) (exec (instr 42) s)).pc =
      if !(decide ((8#32) ≤ (s.x 8).setWidth 32)) then s.pc+440 else s.pc+8 := by
  have hf : (exec (instr 42) s).flags =
      (addWithCarry ((s.x 8).setWidth 32) (~~~(8#32)) true).2 := by rw [instr_42]; rfl
  have hp : (exec (instr 42) s).pc = s.pc+4 := by rw [instr_42]; rfl
  rw [instr_43, Lower.exec_branchCond, hf, hp]
  rw [condition_three, sub_c32]
  simp only [BitVec.add_assoc]
  rfl

theorem short_pc (s : State) (off : Nat) (h8 : s.x 8 = BitVec.ofNat 64 off)
    (ho : off < 65536) :
    (shortExec s).pc = if off < 8 then s.pc+448 else s.pc+16 := by
  let u := execWords [40,41] s
  have hu8 : u.x 8 = s.x 8 := by dsimp only [u]; s_effect <;> rfl
  have hup : u.pc = s.pc+8 := by dsimp only [u]; s_effect
  change (exec (instr 43) (exec (instr 42) u)).pc = _
  rw [lo8_pc, hu8, hup]
  have hc : (!decide ((8#32) ≤ (s.x 8).setWidth 32)) = decide (off < 8) := by
    apply Bool.eq_iff_iff.mpr
    simp only [Bool.not_eq_true', decide_eq_false_iff_not, decide_eq_true_eq]
    rw [h8, BitVec.setWidth_ofNat_of_le (by decide)]
    simp only [BitVec.le_def, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega : off < 2^32)]
    omega
  rw [hc]
  by_cases ht : off < 8 <;> simp [ht, BitVec.add_assoc]

end Lz4W.Paths.S
