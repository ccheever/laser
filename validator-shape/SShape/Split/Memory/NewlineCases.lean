import SShape.Split.Memory.NewlineData
import SShape.Split.Memory.Classifiers

-- @ref LLP 0002.003#34-producers — interpret the guarded newline paths on arbitrary actual machine operands and memories.
namespace SShape.Split.Memory.Newline
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 MacroData
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem source0 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*76)) (condition : Condition 0 source.machine) :
    MacroData.At data base (MacroData.indices data 0) source ∧
      (Word.execute (old 0) source).machine.pc = base+BitVec.ofNat 64 (4*91) := by
  simp +instances [Condition,guard,byte,byteAddress,pointer] at condition
  simp +instances [MacroData.At,old,new,count,exit,MacroData.trace,MacroData.indices,data,MacroData.code,
    Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.exec_memory,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,MacroData.exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.execMemory,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.write,Arm64.State.writeX,Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,pc]
  all_goals generalize h13 : source.machine.x 13 = cursorValue at *
  all_goals generalize h9 : source.machine.x 9 = lengthValue at *
  all_goals generalize h6 : source.machine.x 6 = frameValue at *
  all_goals simp +instances [Mem.readLE] at *
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem target0 (target : FragmentV1Machine.State) (base : Addr)
    (pc : target.machine.pc = base+BitVec.ofNat 64 (4*76)) (condition : Condition 0 target.machine) :
    (Word.execute (new 0) target).machine.pc = base+BitVec.ofNat 64 (4*84) := by
  simp +instances [Condition,guard,byte,byteAddress,pointer] at condition
  simp +instances [MacroData.At,old,new,count,exit,MacroData.trace,MacroData.indices,data,MacroData.code,
    Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.exec_memory,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,MacroData.exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.execMemory,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.write,Arm64.State.writeX,Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,pc]
  all_goals generalize h13 : target.machine.x 13 = cursorValue at *
  all_goals generalize h9 : target.machine.x 9 = lengthValue at *
  all_goals generalize h6 : target.machine.x 6 = frameValue at *
  all_goals simp +instances [Mem.readLE] at *
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem cursor0 (source target : FragmentV1Machine.State)
    (input : source.machine.x 13 = target.machine.x 13) :
    (Word.execute (old 0) source).machine.x 13 = (Word.execute (new 0) target).machine.x 13 := by
  simp +instances [MacroData.At,old,new,count,exit,MacroData.trace,MacroData.indices,data,MacroData.code,
    Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.exec_memory,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,MacroData.exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.execMemory,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.write,Arm64.State.writeX,Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,show (13 : Fin 31).val = 13 from rfl]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem source1 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*76)) (condition : Condition 1 source.machine) :
    MacroData.At data base (MacroData.indices data 1) source ∧
      (Word.execute (old 1) source).machine.pc = base+BitVec.ofNat 64 (4*91) := by
  simp +instances [Condition,guard,byte,byteAddress,pointer] at condition
  simp +instances [MacroData.At,old,new,count,exit,MacroData.trace,MacroData.indices,data,MacroData.code,
    Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.exec_memory,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,MacroData.exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.execMemory,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.write,Arm64.State.writeX,Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,pc]
  all_goals generalize h13 : source.machine.x 13 = cursorValue at *
  all_goals generalize h9 : source.machine.x 9 = lengthValue at *
  all_goals generalize h6 : source.machine.x 6 = frameValue at *
  all_goals simp +instances [Mem.readLE] at *
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem target1 (target : FragmentV1Machine.State) (base : Addr)
    (pc : target.machine.pc = base+BitVec.ofNat 64 (4*76)) (condition : Condition 1 target.machine) :
    (Word.execute (new 1) target).machine.pc = base+BitVec.ofNat 64 (4*84) := by
  simp +instances [Condition,guard,byte,byteAddress,pointer] at condition
  simp +instances [MacroData.At,old,new,count,exit,MacroData.trace,MacroData.indices,data,MacroData.code,
    Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.exec_memory,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,MacroData.exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.execMemory,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.write,Arm64.State.writeX,Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,pc]
  all_goals generalize h13 : target.machine.x 13 = cursorValue at *
  all_goals generalize h9 : target.machine.x 9 = lengthValue at *
  all_goals generalize h6 : target.machine.x 6 = frameValue at *
  all_goals simp +instances [Mem.readLE] at *
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem cursor1 (source target : FragmentV1Machine.State)
    (input : source.machine.x 13 = target.machine.x 13) :
    (Word.execute (old 1) source).machine.x 13 = (Word.execute (new 1) target).machine.x 13 := by
  simp +instances [MacroData.At,old,new,count,exit,MacroData.trace,MacroData.indices,data,MacroData.code,
    Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.exec_memory,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,MacroData.exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.execMemory,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.write,Arm64.State.writeX,Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,show (13 : Fin 31).val = 13 from rfl]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem source2 (source : FragmentV1Machine.State) (base : Addr)
    (pc : source.machine.pc = base+BitVec.ofNat 64 (4*76)) (condition : Condition 2 source.machine) :
    MacroData.At data base (MacroData.indices data 2) source ∧
      (Word.execute (old 2) source).machine.pc = base+BitVec.ofNat 64 (4*76) := by
  simp +instances [Condition,guard,byte,byteAddress,pointer] at condition
  simp +instances [MacroData.At,old,new,count,exit,MacroData.trace,MacroData.indices,data,MacroData.code,
    Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.exec_memory,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,MacroData.exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.execMemory,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.write,Arm64.State.writeX,Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,pc]
  all_goals generalize h13 : source.machine.x 13 = cursorValue at *
  all_goals generalize h9 : source.machine.x 9 = lengthValue at *
  all_goals generalize h6 : source.machine.x 6 = frameValue at *
  all_goals simp +instances [Mem.readLE] at *
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem target2 (target : FragmentV1Machine.State) (base : Addr)
    (pc : target.machine.pc = base+BitVec.ofNat 64 (4*76)) (condition : Condition 2 target.machine) :
    (Word.execute (new 2) target).machine.pc = base+BitVec.ofNat 64 (4*76) := by
  simp +instances [Condition,guard,byte,byteAddress,pointer] at condition
  simp +instances [MacroData.At,old,new,count,exit,MacroData.trace,MacroData.indices,data,MacroData.code,
    Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.exec_memory,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,MacroData.exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.execMemory,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.write,Arm64.State.writeX,Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,pc]
  all_goals generalize h13 : target.machine.x 13 = cursorValue at *
  all_goals generalize h9 : target.machine.x 9 = lengthValue at *
  all_goals generalize h6 : target.machine.x 6 = frameValue at *
  all_goals simp +instances [Mem.readLE] at *
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

theorem cursor2 (source target : FragmentV1Machine.State)
    (input : source.machine.x 13 = target.machine.x 13) :
    (Word.execute (old 2) source).machine.x 13 = (Word.execute (new 2) target).machine.x 13 := by
  simp +instances [MacroData.At,old,new,count,exit,MacroData.trace,MacroData.indices,data,MacroData.code,
    Word.execute,Word.exec,Lower.exec_add,Lower.exec_logical,Lower.exec_wide,Lower.exec_memory,Lower.Utf8Layer.exec_select_any,
    Lower.exec_branch,Lower.exec_branchCond,MacroData.exec_compare,
    Classifiers.exec_sub,Classifiers.exec_add,Classifiers.stackOperand,Arm64.execLogical,Arm64.execMoveWide,Arm64.execMemory,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.write,Arm64.State.writeX,Arm64.State.read,Arm64.State.readX,Arm64.operand,Arm64.shift,Arm64.Width.bits,BitVec.ofNat_eq_ofNat,
    Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters,bne,show (13 : Fin 31).val = 13 from rfl]
  all_goals try simp +instances [BitVec.ofNat_eq_ofNat,Classifiers.condition0,Classifiers.condition1,Classifiers.condition2,Classifiers.condition3,Classifiers.condition8,Classifiers.condition9,BitVec.shiftLeft_zero,Classifiers.inverted_one,Classifiers.one_or,Classifiers.prop_one_or,Classifiers.one_xor_one,Classifiers.folded_letters,Classifiers.digits,Classifiers.letters] at *
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals repeat' apply And.intro
  all_goals repeat' split
  all_goals try simp_all [BitVec.ule_eq_decide,BitVec.ult_eq_decide,BitVec.le_def,BitVec.lt_def,BitVec.toNat_ofNat]
  all_goals bv_omega

end SShape.Split.Memory.Newline
