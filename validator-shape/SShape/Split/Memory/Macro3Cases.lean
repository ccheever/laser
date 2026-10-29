import SShape.Split.Memory.Macro00

-- @ref LLP 0002.003#34-producers — actual scalar and control interpretation for all 64-bit classifier operands.
namespace SShape.Split.Memory.MacroData
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem payload30 (source target : FragmentV1Machine.State)
    (range : Interval 0 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro3 0) source).machine.x 7 =
      (Word.execute macro3.target target).machine.x 7 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,show (7 : Fin 31).val = 7 from rfl]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control30 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : Interval 0 (source.machine.x 4)) :
    At macro3 base (indices macro3 0) source ∧
      (Word.execute (trace macro3 0) source).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,pc]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem payload31 (source target : FragmentV1Machine.State)
    (range : Interval 1 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro3 1) source).machine.x 7 =
      (Word.execute macro3.target target).machine.x 7 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,show (7 : Fin 31).val = 7 from rfl]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control31 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : Interval 1 (source.machine.x 4)) :
    At macro3 base (indices macro3 1) source ∧
      (Word.execute (trace macro3 1) source).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,pc]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem payload32 (source target : FragmentV1Machine.State)
    (range : Interval 2 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro3 2) source).machine.x 7 =
      (Word.execute macro3.target target).machine.x 7 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,show (7 : Fin 31).val = 7 from rfl]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control32 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : Interval 2 (source.machine.x 4)) :
    At macro3 base (indices macro3 2) source ∧
      (Word.execute (trace macro3 2) source).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,pc]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem payload33 (source target : FragmentV1Machine.State)
    (range : Interval 3 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro3 3) source).machine.x 7 =
      (Word.execute macro3.target target).machine.x 7 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,show (7 : Fin 31).val = 7 from rfl]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control33 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : Interval 3 (source.machine.x 4)) :
    At macro3 base (indices macro3 3) source ∧
      (Word.execute (trace macro3 3) source).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,pc]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem payload34 (source target : FragmentV1Machine.State)
    (range : Interval 4 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro3 4) source).machine.x 7 =
      (Word.execute macro3.target target).machine.x 7 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,show (7 : Fin 31).val = 7 from rfl]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control34 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : Interval 4 (source.machine.x 4)) :
    At macro3 base (indices macro3 4) source ∧
      (Word.execute (trace macro3 4) source).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,pc]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem payload35 (source target : FragmentV1Machine.State)
    (range : Interval 5 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro3 5) source).machine.x 7 =
      (Word.execute macro3.target target).machine.x 7 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,show (7 : Fin 31).val = 7 from rfl]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control35 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : Interval 5 (source.machine.x 4)) :
    At macro3 base (indices macro3 5) source ∧
      (Word.execute (trace macro3 5) source).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,pc]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem payload36 (source target : FragmentV1Machine.State)
    (range : Interval 6 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro3 6) source).machine.x 7 =
      (Word.execute macro3.target target).machine.x 7 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,show (7 : Fin 31).val = 7 from rfl]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control36 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : Interval 6 (source.machine.x 4)) :
    At macro3 base (indices macro3 6) source ∧
      (Word.execute (trace macro3 6) source).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,pc]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem payload37 (source target : FragmentV1Machine.State)
    (range : Interval 7 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro3 7) source).machine.x 7 =
      (Word.execute macro3.target target).machine.x 7 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,show (7 : Fin 31).val = 7 from rfl]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control37 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : Interval 7 (source.machine.x 4)) :
    At macro3 base (indices macro3 7) source ∧
      (Word.execute (trace macro3 7) source).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,pc]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem payload38 (source target : FragmentV1Machine.State)
    (range : Interval 8 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro3 8) source).machine.x 7 =
      (Word.execute macro3.target target).machine.x 7 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,show (7 : Fin 31).val = 7 from rfl]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control38 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : Interval 8 (source.machine.x 4)) :
    At macro3 base (indices macro3 8) source ∧
      (Word.execute (trace macro3 8) source).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro3,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,pc]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

end SShape.Split.Memory.MacroData
