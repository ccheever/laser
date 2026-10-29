import SShape.Split.Memory.Macro00

-- @ref LLP 0002.003#34-producers — actual scalar and control interpretation for all 64-bit classifier operands.
namespace SShape.Split.Memory.MacroData
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem payload10 (source target : FragmentV1Machine.State)
    (range : Interval 0 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro1 0) source).machine.x 0 =
      (Word.execute macro1.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem control10 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3390))
    (range : Interval 0 (source.machine.x 4)) :
    At macro1 base (indices macro1 0) source ∧
      (Word.execute (trace macro1 0) source).machine.pc = base+BitVec.ofNat 64 (4*3413) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem payload11 (source target : FragmentV1Machine.State)
    (range : Interval 1 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro1 1) source).machine.x 0 =
      (Word.execute macro1.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem control11 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3390))
    (range : Interval 1 (source.machine.x 4)) :
    At macro1 base (indices macro1 1) source ∧
      (Word.execute (trace macro1 1) source).machine.pc = base+BitVec.ofNat 64 (4*3413) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem payload12 (source target : FragmentV1Machine.State)
    (range : Interval 2 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro1 2) source).machine.x 0 =
      (Word.execute macro1.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem control12 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3390))
    (range : Interval 2 (source.machine.x 4)) :
    At macro1 base (indices macro1 2) source ∧
      (Word.execute (trace macro1 2) source).machine.pc = base+BitVec.ofNat 64 (4*3413) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem payload13 (source target : FragmentV1Machine.State)
    (range : Interval 3 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro1 3) source).machine.x 0 =
      (Word.execute macro1.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem control13 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3390))
    (range : Interval 3 (source.machine.x 4)) :
    At macro1 base (indices macro1 3) source ∧
      (Word.execute (trace macro1 3) source).machine.pc = base+BitVec.ofNat 64 (4*3413) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem payload14 (source target : FragmentV1Machine.State)
    (range : Interval 4 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro1 4) source).machine.x 0 =
      (Word.execute macro1.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem control14 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3390))
    (range : Interval 4 (source.machine.x 4)) :
    At macro1 base (indices macro1 4) source ∧
      (Word.execute (trace macro1 4) source).machine.pc = base+BitVec.ofNat 64 (4*3413) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem payload15 (source target : FragmentV1Machine.State)
    (range : Interval 5 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro1 5) source).machine.x 0 =
      (Word.execute macro1.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem control15 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3390))
    (range : Interval 5 (source.machine.x 4)) :
    At macro1 base (indices macro1 5) source ∧
      (Word.execute (trace macro1 5) source).machine.pc = base+BitVec.ofNat 64 (4*3413) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem payload16 (source target : FragmentV1Machine.State)
    (range : Interval 6 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro1 6) source).machine.x 0 =
      (Word.execute macro1.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem control16 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3390))
    (range : Interval 6 (source.machine.x 4)) :
    At macro1 base (indices macro1 6) source ∧
      (Word.execute (trace macro1 6) source).machine.pc = base+BitVec.ofNat 64 (4*3413) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem payload17 (source target : FragmentV1Machine.State)
    (range : Interval 7 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro1 7) source).machine.x 0 =
      (Word.execute macro1.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem control17 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3390))
    (range : Interval 7 (source.machine.x 4)) :
    At macro1 base (indices macro1 7) source ∧
      (Word.execute (trace macro1 7) source).machine.pc = base+BitVec.ofNat 64 (4*3413) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem payload18 (source target : FragmentV1Machine.State)
    (range : Interval 8 (source.machine.x 4))
    (input : source.machine.x 4 = target.machine.x 4) :
    (Word.execute (trace macro1 8) source).machine.x 0 =
      (Word.execute macro1.target target).machine.x 0 := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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

theorem control18 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*3390))
    (range : Interval 8 (source.machine.x 4)) :
    At macro1 base (indices macro1 8) source ∧
      (Word.execute (trace macro1 8) source).machine.pc = base+BitVec.ofNat 64 (4*3413) := by
  simp +instances [Interval,lower,upper,samples] at range
  simp +instances [At,trace,indices,macro1,code,Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.Utf8Layer.exec_select_any,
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
