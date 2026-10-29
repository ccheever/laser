import SShape.Split.Memory.Macro00

-- @ref LLP 0002.003#34-producers — actual scalar and control interpretation for all 64-bit classifier operands.
namespace SShape.Split.Memory.MacroData
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem payload01 (source target : FragmentV1Machine.State)
    (range : Interval 1 (source.machine.x 12))
    (input : source.machine.x 12 = target.machine.x 12) :
    (Word.execute (trace macro0 1) source).machine.x 0 =
      (Word.execute macro0.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control01 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3362))
    (range : Interval 1 (source.machine.x 12)) :
    At macro0 base (indices macro0 1) source ∧
      (Word.execute (trace macro0 1) source).machine.pc = base+BitVec.ofNat 64 (4*3376) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem payload02 (source target : FragmentV1Machine.State)
    (range : Interval 2 (source.machine.x 12))
    (input : source.machine.x 12 = target.machine.x 12) :
    (Word.execute (trace macro0 2) source).machine.x 0 =
      (Word.execute macro0.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control02 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3362))
    (range : Interval 2 (source.machine.x 12)) :
    At macro0 base (indices macro0 2) source ∧
      (Word.execute (trace macro0 2) source).machine.pc = base+BitVec.ofNat 64 (4*3376) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem payload03 (source target : FragmentV1Machine.State)
    (range : Interval 3 (source.machine.x 12))
    (input : source.machine.x 12 = target.machine.x 12) :
    (Word.execute (trace macro0 3) source).machine.x 0 =
      (Word.execute macro0.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control03 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3362))
    (range : Interval 3 (source.machine.x 12)) :
    At macro0 base (indices macro0 3) source ∧
      (Word.execute (trace macro0 3) source).machine.pc = base+BitVec.ofNat 64 (4*3376) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem payload04 (source target : FragmentV1Machine.State)
    (range : Interval 4 (source.machine.x 12))
    (input : source.machine.x 12 = target.machine.x 12) :
    (Word.execute (trace macro0 4) source).machine.x 0 =
      (Word.execute macro0.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control04 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3362))
    (range : Interval 4 (source.machine.x 12)) :
    At macro0 base (indices macro0 4) source ∧
      (Word.execute (trace macro0 4) source).machine.pc = base+BitVec.ofNat 64 (4*3376) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem payload05 (source target : FragmentV1Machine.State)
    (range : Interval 5 (source.machine.x 12))
    (input : source.machine.x 12 = target.machine.x 12) :
    (Word.execute (trace macro0 5) source).machine.x 0 =
      (Word.execute macro0.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control05 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3362))
    (range : Interval 5 (source.machine.x 12)) :
    At macro0 base (indices macro0 5) source ∧
      (Word.execute (trace macro0 5) source).machine.pc = base+BitVec.ofNat 64 (4*3376) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem payload06 (source target : FragmentV1Machine.State)
    (range : Interval 6 (source.machine.x 12))
    (input : source.machine.x 12 = target.machine.x 12) :
    (Word.execute (trace macro0 6) source).machine.x 0 =
      (Word.execute macro0.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control06 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3362))
    (range : Interval 6 (source.machine.x 12)) :
    At macro0 base (indices macro0 6) source ∧
      (Word.execute (trace macro0 6) source).machine.pc = base+BitVec.ofNat 64 (4*3376) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem payload07 (source target : FragmentV1Machine.State)
    (range : Interval 7 (source.machine.x 12))
    (input : source.machine.x 12 = target.machine.x 12) :
    (Word.execute (trace macro0 7) source).machine.x 0 =
      (Word.execute macro0.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control07 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3362))
    (range : Interval 7 (source.machine.x 12)) :
    At macro0 base (indices macro0 7) source ∧
      (Word.execute (trace macro0 7) source).machine.pc = base+BitVec.ofNat 64 (4*3376) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem payload08 (source target : FragmentV1Machine.State)
    (range : Interval 8 (source.machine.x 12))
    (input : source.machine.x 12 = target.machine.x 12) :
    (Word.execute (trace macro0 8) source).machine.x 0 =
      (Word.execute macro0.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.State.write,Arm64.State.writeX,
    Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem control08 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3362))
    (range : Interval 8 (source.machine.x 12)) :
    At macro0 base (indices macro0 8) source ∧
      (Word.execute (trace macro0 8) source).machine.pc = base+BitVec.ofNat 64 (4*3376) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro0,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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
