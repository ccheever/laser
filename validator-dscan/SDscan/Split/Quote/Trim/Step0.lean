import SDscan.Split.Quote.Trim.Data
/-! [inferred] Independently checked numeric transitions of the actual trimmer.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain guarded arithmetic in the source loop.
-/
namespace SDscan.Split.Quote.Trim
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
set_option linter.unusedVariables false
theorem step_1066 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1066 s) : Facts start limit (nextIndex 1066 s) (Arm64.exec (Dead.code 1066) s) := by
  have actual : Dead.code 1066 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x13#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0b#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x13#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0b#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 19 then s.x 11 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x13#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0b#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
    dsimp only [Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1067 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1067 s) : Facts start limit (nextIndex 1067 s) (Arm64.exec (Dead.code 1067) s) := by
  have actual : Dead.code 1067 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x14#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x09#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x14#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x09#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 20 then s.x 9 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x14#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x09#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
    dsimp only [Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1068 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1068 s) : Facts start limit (nextIndex 1068 s) (Arm64.exec (Dead.code 1068) s) := by
  have actual : Dead.code 1068 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x01#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x09#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x01#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x09#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 1 then s.x 9 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x01#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x09#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
    dsimp only [Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1069 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1069 s) : Facts start limit (nextIndex 1069 s) (Arm64.exec (Dead.code 1069) s) := by
  have actual : Dead.code 1069 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x0b#5   (Validator.Arm64.Operand.shifted 0x09#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x0b#5   (Validator.Arm64.Operand.shifted 0x09#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 11) (s.x 9)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x0b#5   (Validator.Arm64.Operand.shifted 0x09#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
    rw [SShape.Split.Memory.Classifiers.exec_sub]
    dsimp only [SShape.Split.Memory.Classifiers.stackOperand,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1070 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1070 s) : Facts start limit (nextIndex 1070 s) (Arm64.exec (Dead.code 1070) s) := by
  have actual : Dead.code 1070 = Validator.Arm64.Instr.branchCond 0x9#4 0x00000000000002c4#64 := by decide +kernel
  cases chosen : Arm64.condition s.flags 9
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1071 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1071 s) : Facts start limit (nextIndex 1071 s) (Arm64.exec (Dead.code 1071) s) := by
  have actual : Dead.code 1071 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x15#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0b#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x15#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0b#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 21 then s.x 11 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x15#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0b#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
    dsimp only [Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1072 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1072 s) : Facts start limit (nextIndex 1072 s) (Arm64.exec (Dead.code 1072) s) := by
  have actual : Dead.code 1072 = Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x16#5 0x0001#16 0 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x16#5 0x0001#16 0) s = {s with pc := s.pc+4,x := fun r => if r.val = 22 then 1 else s.x r} := by
    change {Arm64.execMoveWide s  (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x16#5 0x0001#16 0 with pc := s.pc+4} = _
    dsimp only [Arm64.execMoveWide,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1073 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1073 s) : Facts start limit (nextIndex 1073 s) (Arm64.exec (Dead.code 1073) s) := by
  have actual : Dead.code 1073 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   false   0x17#5   0x0b#5   (Validator.Arm64.Operand.imm 0x0000000000000001#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   false   0x17#5   0x0b#5   (Validator.Arm64.Operand.imm 0x0000000000000001#64)) s = {s with pc := s.pc+4,x := fun r => if r.val = 23 then (s.x 11-(1)) else s.x r} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   false   0x17#5   0x0b#5   (Validator.Arm64.Operand.imm 0x0000000000000001#64) with pc := s.pc+4} = _
    rw [SShape.Split.Memory.Classifiers.exec_sub]
    dsimp only [SShape.Split.Memory.Classifiers.stackOperand,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1074 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1074 s) : Facts start limit (nextIndex 1074 s) (Arm64.exec (Dead.code 1074) s) := by
  have actual : Dead.code 1074 = Validator.Arm64.Instr.memory   true   (Validator.Arm64.Size.x)   0x01#5   0x06#5   (Validator.Arm64.Address.offset 0x0000000000000440#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.memory   true   (Validator.Arm64.Size.x)   0x01#5   0x06#5   (Validator.Arm64.Address.offset 0x0000000000000440#64)) s = {s with pc := s.pc+4,x := fun r => if r.val = 1 then ((s.mem.readLE (s.x 6+1088) 8).setWidth 64) else s.x r} := by
    change {Arm64.execMemory s    true   (Validator.Arm64.Size.x)   0x01#5   0x06#5   (Validator.Arm64.Address.offset 0x0000000000000440#64) with pc := s.pc+4} = _
    dsimp only [Arm64.execMemory,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1075 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1075 s) : Facts start limit (nextIndex 1075 s) (Arm64.exec (Dead.code 1075) s) := by
  have actual : Dead.code 1075 = Validator.Arm64.Instr.memory   true   (Validator.Arm64.Size.b)   0x18#5   0x01#5   (Validator.Arm64.Address.reg 0x17#5 (Validator.Arm64.Extend.uxtx) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.memory   true   (Validator.Arm64.Size.b)   0x18#5   0x01#5   (Validator.Arm64.Address.reg 0x17#5 (Validator.Arm64.Extend.uxtx) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 24 then ((s.mem.readLE (s.x 1+s.x 23) 1).setWidth 64) else s.x r} := by
    change {Arm64.execMemory s    true   (Validator.Arm64.Size.b)   0x18#5   0x01#5   (Validator.Arm64.Address.reg 0x17#5 (Validator.Arm64.Extend.uxtx) 0) with pc := s.pc+4} = _
    dsimp only [Arm64.execMemory,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1076 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1076 s) : Facts start limit (nextIndex 1076 s) (Arm64.exec (Dead.code 1076) s) := by
  have actual : Dead.code 1076 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x19#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x18#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x19#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x18#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 25 then s.x 24 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x19#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x18#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
    dsimp only [Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1077 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1077 s) : Facts start limit (nextIndex 1077 s) (Arm64.exec (Dead.code 1077) s) := by
  have actual : Dead.code 1077 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x0c#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x18#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x0c#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x18#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 12 then s.x 24 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x0c#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x18#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
    dsimp only [Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1078 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1078 s) : Facts start limit (nextIndex 1078 s) (Arm64.exec (Dead.code 1078) s) := by
  have actual : Dead.code 1078 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x1a#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x1a#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 26 then s.x 12 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x1a#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
    dsimp only [Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1079 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1079 s) : Facts start limit (nextIndex 1079 s) (Arm64.exec (Dead.code 1079) s) := by
  have actual : Dead.code 1079 = Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x1b#5 0x0020#16 0 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x1b#5 0x0020#16 0) s = {s with pc := s.pc+4,x := fun r => if r.val = 27 then 32 else s.x r} := by
    change {Arm64.execMoveWide s  (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x1b#5 0x0020#16 0 with pc := s.pc+4} = _
    dsimp only [Arm64.execMoveWide,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1080 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1080 s) : Facts start limit (nextIndex 1080 s) (Arm64.exec (Dead.code 1080) s) := by
  have actual : Dead.code 1080 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x0c#5   (Validator.Arm64.Operand.imm 0x0000000000000020#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x0c#5   (Validator.Arm64.Operand.imm 0x0000000000000020#64)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 12) (32)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x0c#5   (Validator.Arm64.Operand.imm 0x0000000000000020#64) with pc := s.pc+4} = _
    rw [SShape.Split.Memory.Classifiers.exec_sub]
    dsimp only [SShape.Split.Memory.Classifiers.stackOperand,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1081 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1081 s) : Facts start limit (nextIndex 1081 s) (Arm64.exec (Dead.code 1081) s) := by
  have actual : Dead.code 1081 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x1c#5 0x1f#5 0x1f#5 0x1#4 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x1c#5 0x1f#5 0x1f#5 0x1#4) s = {s with pc := s.pc+4,x := fun r => if r.val = 28 then (if Arm64.condition s.flags 1 then 0 else 1) else s.x r} := rfl
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1082 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1082 s) : Facts start limit (nextIndex 1082 s) (Arm64.exec (Dead.code 1082) s) := by
  have actual : Dead.code 1082 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x1c#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x1c#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 3 then s.x 28 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x1c#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
    dsimp only [Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1083 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1083 s) : Facts start limit (nextIndex 1083 s) (Arm64.exec (Dead.code 1083) s) := by
  have actual : Dead.code 1083 = Validator.Arm64.Instr.branchCond 0x1#4 0x0000000000000008#64 := by decide +kernel
  cases chosen : Arm64.condition s.flags 1
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1084 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1084 s) : Facts start limit (nextIndex 1084 s) (Arm64.exec (Dead.code 1084) s) := by
  have actual : Dead.code 1084 = Validator.Arm64.Instr.branch false 0x0000000000000028#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1085 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1085 s) : Facts start limit (nextIndex 1085 s) (Arm64.exec (Dead.code 1085) s) := by
  have actual : Dead.code 1085 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 3 then s.x 12 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
    dsimp only [Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1086 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1086 s) : Facts start limit (nextIndex 1086 s) (Arm64.exec (Dead.code 1086) s) := by
  have actual : Dead.code 1086 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000009#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000009#64)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 3) (9)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000009#64) with pc := s.pc+4} = _
    rw [SShape.Split.Memory.Classifiers.exec_sub]
    dsimp only [SShape.Split.Memory.Classifiers.stackOperand,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1087 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1087 s) : Facts start limit (nextIndex 1087 s) (Arm64.exec (Dead.code 1087) s) := by
  have actual : Dead.code 1087 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x3#4 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x3#4) s = {s with pc := s.pc+4,x := fun r => if r.val = 4 then (if Arm64.condition s.flags 3 then 0 else 1) else s.x r} := rfl
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1088 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1088 s) : Facts start limit (nextIndex 1088 s) (Arm64.exec (Dead.code 1088) s) := by
  have actual : Dead.code 1088 = Validator.Arm64.Instr.branchCond 0x3#4 0x0000000000000014#64 := by decide +kernel
  cases chosen : Arm64.condition s.flags 3
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1089 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1089 s) : Facts start limit (nextIndex 1089 s) (Arm64.exec (Dead.code 1089) s) := by
  have actual : Dead.code 1089 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 3 then s.x 12 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
    dsimp only [Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1090 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1090 s) : Facts start limit (nextIndex 1090 s) (Arm64.exec (Dead.code 1090) s) := by
  have actual : Dead.code 1090 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x000000000000000d#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x000000000000000d#64)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 3) (13)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x000000000000000d#64) with pc := s.pc+4} = _
    rw [SShape.Split.Memory.Classifiers.exec_sub]
    dsimp only [SShape.Split.Memory.Classifiers.stackOperand,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1091 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1091 s) : Facts start limit (nextIndex 1091 s) (Arm64.exec (Dead.code 1091) s) := by
  have actual : Dead.code 1091 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x8#4 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x8#4) s = {s with pc := s.pc+4,x := fun r => if r.val = 4 then (if Arm64.condition s.flags 8 then 0 else 1) else s.x r} := rfl
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1092 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1092 s) : Facts start limit (nextIndex 1092 s) (Arm64.exec (Dead.code 1092) s) := by
  have actual : Dead.code 1092 = Validator.Arm64.Instr.branch false 0x0000000000000004#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1093 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1093 s) : Facts start limit (nextIndex 1093 s) (Arm64.exec (Dead.code 1093) s) := by
  have actual : Dead.code 1093 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x04#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x04#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 3 then s.x 4 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x04#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
    dsimp only [Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1094 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1094 s) : Facts start limit (nextIndex 1094 s) (Arm64.exec (Dead.code 1094) s) := by
  have actual : Dead.code 1094 = Validator.Arm64.Instr.compareBranch (Validator.Arm64.Width.x64) false 0x03#5 0x0000000000000014#64 := by decide +kernel
  cases chosen : (s.read .x64 3 != 0) == false
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1095 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1095 s) : Facts start limit (nextIndex 1095 s) (Arm64.exec (Dead.code 1095) s) := by
  have actual : Dead.code 1095 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0b#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0b#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 3 then s.x 11 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0b#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
    dsimp only [Arm64.execLogical,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.address,Arm64.extend,Arm64.writeback,Arm64.Size.bytes]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1096 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1096 s) : Facts start limit (nextIndex 1096 s) (Arm64.exec (Dead.code 1096) s) := by
  have actual : Dead.code 1096 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   false   0x0b#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000001#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   false   0x0b#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000001#64)) s = {s with pc := s.pc+4,x := fun r => if r.val = 11 then (s.x 3-(1)) else s.x r} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   false   0x0b#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000001#64) with pc := s.pc+4} = _
    rw [SShape.Split.Memory.Classifiers.exec_sub]
    dsimp only [SShape.Split.Memory.Classifiers.stackOperand,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,Arm64.operand,Arm64.shift]
    simp
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals rw [executed]
  all_goals clear actual executed
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1097 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1097 s) : Facts start limit (nextIndex 1097 s) (Arm64.exec (Dead.code 1097) s) := by
  have actual : Dead.code 1097 = Validator.Arm64.Instr.branch false 0xffffffffffffff84#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem chunk_0 (i : Nat) (lo : 1066 ≤ i) (hi : i < 1098)
    (start limit : Nat) (small : start+3 < 2^64) (state : Arm64.State)
    (before : Facts start limit i state) : Facts start limit (nextIndex i state) (Arm64.exec (Dead.code i) state) := by
  have options : i = 1066 ∨ i = 1067 ∨ i = 1068 ∨ i = 1069 ∨ i = 1070 ∨ i = 1071 ∨ i = 1072 ∨ i = 1073 ∨ i = 1074 ∨ i = 1075 ∨ i = 1076 ∨ i = 1077 ∨ i = 1078 ∨ i = 1079 ∨ i = 1080 ∨ i = 1081 ∨ i = 1082 ∨ i = 1083 ∨ i = 1084 ∨ i = 1085 ∨ i = 1086 ∨ i = 1087 ∨ i = 1088 ∨ i = 1089 ∨ i = 1090 ∨ i = 1091 ∨ i = 1092 ∨ i = 1093 ∨ i = 1094 ∨ i = 1095 ∨ i = 1096 ∨ i = 1097 := by omega
  rcases options with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact step_1066 start limit small state before
  · exact step_1067 start limit small state before
  · exact step_1068 start limit small state before
  · exact step_1069 start limit small state before
  · exact step_1070 start limit small state before
  · exact step_1071 start limit small state before
  · exact step_1072 start limit small state before
  · exact step_1073 start limit small state before
  · exact step_1074 start limit small state before
  · exact step_1075 start limit small state before
  · exact step_1076 start limit small state before
  · exact step_1077 start limit small state before
  · exact step_1078 start limit small state before
  · exact step_1079 start limit small state before
  · exact step_1080 start limit small state before
  · exact step_1081 start limit small state before
  · exact step_1082 start limit small state before
  · exact step_1083 start limit small state before
  · exact step_1084 start limit small state before
  · exact step_1085 start limit small state before
  · exact step_1086 start limit small state before
  · exact step_1087 start limit small state before
  · exact step_1088 start limit small state before
  · exact step_1089 start limit small state before
  · exact step_1090 start limit small state before
  · exact step_1091 start limit small state before
  · exact step_1092 start limit small state before
  · exact step_1093 start limit small state before
  · exact step_1094 start limit small state before
  · exact step_1095 start limit small state before
  · exact step_1096 start limit small state before
  · exact step_1097 start limit small state before

end SDscan.Split.Quote.Trim
