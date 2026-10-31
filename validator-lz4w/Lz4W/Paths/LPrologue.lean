import Lz4W.Paths.LCopyMemory

/-! [inferred] The literal prologue checks both extents before calculating the
copy ends. Its margin test selects the exact frozen route.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — literal guards.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 400000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

@[simp] theorem exec_ccmp (s : State) (rn : Reg) (rhs : Operand) (cond nzcv : BitVec 4) :
    exec (.condCompare .x64 true rn rhs cond nzcv) s =
      {s with flags := if condition s.flags cond then
        cmpFlags (s.readX rn) ((operand s .x64 rhs).setWidth 64) else flagsOfBits nzcv,
              pc := s.pc+4} := rfl

@[simp] theorem cmpFlags_eq (a b : Addr) : condition (cmpFlags a b) 0#4 = (a == b) := condition_eq a b
@[simp] theorem cmpFlags_hs (a b : Addr) : condition (cmpFlags a b) 2#4 = decide (b.toNat ≤ a.toNat) := condition_hs a b
@[simp] theorem cmpFlags_lo (a b : Addr) : condition (cmpFlags a b) 3#4 = decide (a.toNat < b.toNat) := condition_lo a b
@[simp] theorem cmpFlags_hi (a b : Addr) : condition (cmpFlags a b) 8#4 = decide (b.toNat < a.toNat) := condition_hi a b
@[simp] theorem cmpFlags_ls (a b : Addr) : condition (cmpFlags a b) 9#4 = decide (a.toNat ≤ b.toNat) := condition_ls a b

def prologue : List Nat := [64,65,66,67,68,69,70,71,72,73,74,75,76]

theorem inputGuard_eq (s : State)
    (hle : (s.x 7).toNat ≤ (s.x 1-s.x 0).toNat) :
    execute [64,65,66] s =
      {s.writeX 12 (s.x 1-s.x 0) with
        flags := cmpFlags (s.x 7) (s.x 1-s.x 0), pc := s.pc+12} := by
  simp only [execute, word_64, word_65, word_66, exec_sub, exec_cmp, Lower.exec_branchCond]
  simp [operandSP, operand, shift, State.read, State.readX, State.writeX, Width.bits,
    show (7 : Fin 31).val = 7 from rfl, show (12 : Fin 31).val = 12 from rfl,
    cmpFlags, show ¬(s.x 1-s.x 0).toNat < (s.x 7).toNat by omega, BitVec.add_assoc]
  simpa only [BitVec.toNat_sub] using hle

theorem outputGuard_eq (s : State)
    (hle : (s.x 7).toNat ≤ (s.x 3-s.x 2).toNat) :
    execute [67,68,69] s =
      {s.writeX 13 (s.x 3-s.x 2) with
        flags := cmpFlags (s.x 7) (s.x 3-s.x 2), pc := s.pc+12} := by
  simp only [execute, word_67, word_68, word_69, exec_sub, exec_cmp, Lower.exec_branchCond]
  simp [operandSP, operand, shift, State.read, State.readX, State.writeX, Width.bits,
    show (7 : Fin 31).val = 7 from rfl, show (13 : Fin 31).val = 13 from rfl,
    cmpFlags, show ¬(s.x 3-s.x 2).toNat < (s.x 7).toNat by omega, BitVec.add_assoc]
  simpa only [BitVec.toNat_sub] using hle

theorem inputGuard_follows (c : Context) (s : State) (hpc : s.pc = pc c 64) :
    Follows c [64,65,66] s := by
  simp only [Follows, word_64, word_65, word_66, exec_sub, exec_cmp]
  simp [hpc, AccessSafe, accesses, pc, ptr, BitVec.add_assoc]

theorem outputGuard_follows (c : Context) (s : State) (hpc : s.pc = pc c 67) :
    Follows c [67,68,69] s := by
  simp only [Follows, word_67, word_68, word_69, exec_sub, exec_cmp]
  simp [hpc, AccessSafe, accesses, pc, ptr, BitVec.add_assoc]

theorem margins_follows (c : Context) (s : State) (hpc : s.pc = pc c 70) :
    Follows c [70,71,72,73,74,75,76] s := by
  simp only [Follows, word_70, word_71, word_72, word_73, word_74, word_75, word_76,
    exec_add, exec_sub, exec_cmp, exec_ccmp]
  simp [hpc, AccessSafe, accesses, pc, ptr, BitVec.add_assoc]

end Lz4W.Paths.L
