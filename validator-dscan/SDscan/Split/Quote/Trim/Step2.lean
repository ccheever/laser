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
theorem step_1130 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1130 s) : Facts start limit (nextIndex 1130 s) (Arm64.exec (Dead.code 1130) s) := by
  have actual : Dead.code 1130 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x04#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x09#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x04#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x09#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 4 then s.x 9 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x04#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x09#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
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

theorem step_1131 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1131 s) : Facts start limit (nextIndex 1131 s) (Arm64.exec (Dead.code 1131) s) := by
  have actual : Dead.code 1131 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   false   false   0x00#5   0x04#5   (Validator.Arm64.Operand.imm 0x0000000000000003#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   false   false   0x00#5   0x04#5   (Validator.Arm64.Operand.imm 0x0000000000000003#64)) s = {s with pc := s.pc+4,x := fun r => if r.val = 0 then (s.x 4+(3)) else s.x r} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   false   false   0x00#5   0x04#5   (Validator.Arm64.Operand.imm 0x0000000000000003#64) with pc := s.pc+4} = _
    rw [SShape.Split.Memory.Classifiers.exec_add]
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

theorem step_1132 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1132 s) : Facts start limit (nextIndex 1132 s) (Arm64.exec (Dead.code 1132) s) := by
  have actual : Dead.code 1132 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x04#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x00#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x04#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x00#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 4 then s.x 0 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x04#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x00#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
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

theorem step_1133 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1133 s) : Facts start limit (nextIndex 1133 s) (Arm64.exec (Dead.code 1133) s) := by
  have actual : Dead.code 1133 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x01#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x04#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x01#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x04#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 1 then s.x 4 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x01#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x04#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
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

theorem step_1134 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1134 s) : Facts start limit (nextIndex 1134 s) (Arm64.exec (Dead.code 1134) s) := by
  have actual : Dead.code 1134 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.shifted 0x04#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.shifted 0x04#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 3) (s.x 4)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.shifted 0x04#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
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

theorem step_1135 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1135 s) : Facts start limit (nextIndex 1135 s) (Arm64.exec (Dead.code 1135) s) := by
  have actual : Dead.code 1135 = Validator.Arm64.Instr.branchCond 0x3#4 0x00000000000001b8#64 := by decide +kernel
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

theorem step_1136 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1136 s) : Facts start limit (nextIndex 1136 s) (Arm64.exec (Dead.code 1136) s) := by
  have actual : Dead.code 1136 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0b#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1137 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1137 s) : Facts start limit (nextIndex 1137 s) (Arm64.exec (Dead.code 1137) s) := by
  have actual : Dead.code 1137 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   false   0x00#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000003#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   false   0x00#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000003#64)) s = {s with pc := s.pc+4,x := fun r => if r.val = 0 then (s.x 3-(3)) else s.x r} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   false   0x00#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000003#64) with pc := s.pc+4} = _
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

theorem step_1138 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1138 s) : Facts start limit (nextIndex 1138 s) (Arm64.exec (Dead.code 1138) s) := by
  have actual : Dead.code 1138 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x00#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x00#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 3 then s.x 0 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x00#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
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

theorem step_1139 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1139 s) : Facts start limit (nextIndex 1139 s) (Arm64.exec (Dead.code 1139) s) := by
  have actual : Dead.code 1139 = Validator.Arm64.Instr.memory   true   (Validator.Arm64.Size.x)   0x01#5   0x06#5   (Validator.Arm64.Address.offset 0x0000000000000440#64) := by decide +kernel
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

theorem step_1140 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1140 s) : Facts start limit (nextIndex 1140 s) (Arm64.exec (Dead.code 1140) s) := by
  have actual : Dead.code 1140 = Validator.Arm64.Instr.memory   true   (Validator.Arm64.Size.b)   0x0d#5   0x01#5   (Validator.Arm64.Address.reg 0x03#5 (Validator.Arm64.Extend.uxtx) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.memory   true   (Validator.Arm64.Size.b)   0x0d#5   0x01#5   (Validator.Arm64.Address.reg 0x03#5 (Validator.Arm64.Extend.uxtx) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 13 then ((s.mem.readLE (s.x 1+s.x 3) 1).setWidth 64) else s.x r} := by
    change {Arm64.execMemory s    true   (Validator.Arm64.Size.b)   0x0d#5   0x01#5   (Validator.Arm64.Address.reg 0x03#5 (Validator.Arm64.Extend.uxtx) 0) with pc := s.pc+4} = _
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

theorem step_1141 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1141 s) : Facts start limit (nextIndex 1141 s) (Arm64.exec (Dead.code 1141) s) := by
  have actual : Dead.code 1141 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0b#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1142 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1142 s) : Facts start limit (nextIndex 1142 s) (Arm64.exec (Dead.code 1142) s) := by
  have actual : Dead.code 1142 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   false   0x00#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000002#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   false   0x00#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000002#64)) s = {s with pc := s.pc+4,x := fun r => if r.val = 0 then (s.x 3-(2)) else s.x r} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   false   0x00#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000002#64) with pc := s.pc+4} = _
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

theorem step_1143 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1143 s) : Facts start limit (nextIndex 1143 s) (Arm64.exec (Dead.code 1143) s) := by
  have actual : Dead.code 1143 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x00#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x00#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 3 then s.x 0 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x00#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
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

theorem step_1144 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1144 s) : Facts start limit (nextIndex 1144 s) (Arm64.exec (Dead.code 1144) s) := by
  have actual : Dead.code 1144 = Validator.Arm64.Instr.memory   true   (Validator.Arm64.Size.b)   0x0e#5   0x01#5   (Validator.Arm64.Address.reg 0x03#5 (Validator.Arm64.Extend.uxtx) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.memory   true   (Validator.Arm64.Size.b)   0x0e#5   0x01#5   (Validator.Arm64.Address.reg 0x03#5 (Validator.Arm64.Extend.uxtx) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 14 then ((s.mem.readLE (s.x 1+s.x 3) 1).setWidth 64) else s.x r} := by
    change {Arm64.execMemory s    true   (Validator.Arm64.Size.b)   0x0e#5   0x01#5   (Validator.Arm64.Address.reg 0x03#5 (Validator.Arm64.Extend.uxtx) 0) with pc := s.pc+4} = _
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

theorem step_1145 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1145 s) : Facts start limit (nextIndex 1145 s) (Arm64.exec (Dead.code 1145) s) := by
  have actual : Dead.code 1145 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0d#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0d#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 3 then s.x 13 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0d#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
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

theorem step_1146 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1146 s) : Facts start limit (nextIndex 1146 s) (Arm64.exec (Dead.code 1146) s) := by
  have actual : Dead.code 1146 = Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00e1#16 0 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00e1#16 0) s = {s with pc := s.pc+4,x := fun r => if r.val = 1 then 225 else s.x r} := by
    change {Arm64.execMoveWide s  (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00e1#16 0 with pc := s.pc+4} = _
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

theorem step_1147 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1147 s) : Facts start limit (nextIndex 1147 s) (Arm64.exec (Dead.code 1147) s) := by
  have actual : Dead.code 1147 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000e1#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000e1#64)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 3) (225)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000e1#64) with pc := s.pc+4} = _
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

theorem step_1148 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1148 s) : Facts start limit (nextIndex 1148 s) (Arm64.exec (Dead.code 1148) s) := by
  have actual : Dead.code 1148 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x1#4 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x1#4) s = {s with pc := s.pc+4,x := fun r => if r.val = 4 then (if Arm64.condition s.flags 1 then 0 else 1) else s.x r} := rfl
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

theorem step_1149 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1149 s) : Facts start limit (nextIndex 1149 s) (Arm64.exec (Dead.code 1149) s) := by
  have actual : Dead.code 1149 = Validator.Arm64.Instr.branchCond 0x1#4 0x0000000000000018#64 := by decide +kernel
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

theorem step_1150 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1150 s) : Facts start limit (nextIndex 1150 s) (Arm64.exec (Dead.code 1150) s) := by
  have actual : Dead.code 1150 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0e#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0e#5 (Validator.Arm64.Shift.lsl) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 3 then s.x 14 else s.x r} := by
    change {Arm64.execLogical s    (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0e#5 (Validator.Arm64.Shift.lsl) 0) with pc := s.pc+4} = _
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

theorem step_1151 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1151 s) : Facts start limit (nextIndex 1151 s) (Arm64.exec (Dead.code 1151) s) := by
  have actual : Dead.code 1151 = Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x009a#16 0 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x009a#16 0) s = {s with pc := s.pc+4,x := fun r => if r.val = 1 then 154 else s.x r} := by
    change {Arm64.execMoveWide s  (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x009a#16 0 with pc := s.pc+4} = _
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

theorem step_1152 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1152 s) : Facts start limit (nextIndex 1152 s) (Arm64.exec (Dead.code 1152) s) := by
  have actual : Dead.code 1152 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x000000000000009a#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x000000000000009a#64)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 3) (154)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x000000000000009a#64) with pc := s.pc+4} = _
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

theorem step_1153 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1153 s) : Facts start limit (nextIndex 1153 s) (Arm64.exec (Dead.code 1153) s) := by
  have actual : Dead.code 1153 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x1#4 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x1#4) s = {s with pc := s.pc+4,x := fun r => if r.val = 4 then (if Arm64.condition s.flags 1 then 0 else 1) else s.x r} := rfl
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

theorem step_1154 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1154 s) : Facts start limit (nextIndex 1154 s) (Arm64.exec (Dead.code 1154) s) := by
  have actual : Dead.code 1154 = Validator.Arm64.Instr.branch false 0x0000000000000004#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1155 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1155 s) : Facts start limit (nextIndex 1155 s) (Arm64.exec (Dead.code 1155) s) := by
  have actual : Dead.code 1155 = Validator.Arm64.Instr.branchCond 0x1#4 0x0000000000000018#64 := by decide +kernel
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

theorem step_1156 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1156 s) : Facts start limit (nextIndex 1156 s) (Arm64.exec (Dead.code 1156) s) := by
  have actual : Dead.code 1156 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1157 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1157 s) : Facts start limit (nextIndex 1157 s) (Arm64.exec (Dead.code 1157) s) := by
  have actual : Dead.code 1157 = Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x0080#16 0 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x0080#16 0) s = {s with pc := s.pc+4,x := fun r => if r.val = 1 then 128 else s.x r} := by
    change {Arm64.execMoveWide s  (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x0080#16 0 with pc := s.pc+4} = _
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

theorem step_1158 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1158 s) : Facts start limit (nextIndex 1158 s) (Arm64.exec (Dead.code 1158) s) := by
  have actual : Dead.code 1158 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000080#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000080#64)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 3) (128)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000080#64) with pc := s.pc+4} = _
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

theorem step_1159 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1159 s) : Facts start limit (nextIndex 1159 s) (Arm64.exec (Dead.code 1159) s) := by
  have actual : Dead.code 1159 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x1#4 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x1#4) s = {s with pc := s.pc+4,x := fun r => if r.val = 4 then (if Arm64.condition s.flags 1 then 0 else 1) else s.x r} := rfl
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

theorem step_1160 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1160 s) : Facts start limit (nextIndex 1160 s) (Arm64.exec (Dead.code 1160) s) := by
  have actual : Dead.code 1160 = Validator.Arm64.Instr.branch false 0x0000000000000004#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1161 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1161 s) : Facts start limit (nextIndex 1161 s) (Arm64.exec (Dead.code 1161) s) := by
  have actual : Dead.code 1161 = Validator.Arm64.Instr.branchCond 0x1#4 0x0000000000000008#64 := by decide +kernel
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

theorem chunk_2 (i : Nat) (lo : 1130 ≤ i) (hi : i < 1162)
    (start limit : Nat) (small : start+3 < 2^64) (state : Arm64.State)
    (before : Facts start limit i state) : Facts start limit (nextIndex i state) (Arm64.exec (Dead.code i) state) := by
  have options : i = 1130 ∨ i = 1131 ∨ i = 1132 ∨ i = 1133 ∨ i = 1134 ∨ i = 1135 ∨ i = 1136 ∨ i = 1137 ∨ i = 1138 ∨ i = 1139 ∨ i = 1140 ∨ i = 1141 ∨ i = 1142 ∨ i = 1143 ∨ i = 1144 ∨ i = 1145 ∨ i = 1146 ∨ i = 1147 ∨ i = 1148 ∨ i = 1149 ∨ i = 1150 ∨ i = 1151 ∨ i = 1152 ∨ i = 1153 ∨ i = 1154 ∨ i = 1155 ∨ i = 1156 ∨ i = 1157 ∨ i = 1158 ∨ i = 1159 ∨ i = 1160 ∨ i = 1161 := by omega
  rcases options with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact step_1130 start limit small state before
  · exact step_1131 start limit small state before
  · exact step_1132 start limit small state before
  · exact step_1133 start limit small state before
  · exact step_1134 start limit small state before
  · exact step_1135 start limit small state before
  · exact step_1136 start limit small state before
  · exact step_1137 start limit small state before
  · exact step_1138 start limit small state before
  · exact step_1139 start limit small state before
  · exact step_1140 start limit small state before
  · exact step_1141 start limit small state before
  · exact step_1142 start limit small state before
  · exact step_1143 start limit small state before
  · exact step_1144 start limit small state before
  · exact step_1145 start limit small state before
  · exact step_1146 start limit small state before
  · exact step_1147 start limit small state before
  · exact step_1148 start limit small state before
  · exact step_1149 start limit small state before
  · exact step_1150 start limit small state before
  · exact step_1151 start limit small state before
  · exact step_1152 start limit small state before
  · exact step_1153 start limit small state before
  · exact step_1154 start limit small state before
  · exact step_1155 start limit small state before
  · exact step_1156 start limit small state before
  · exact step_1157 start limit small state before
  · exact step_1158 start limit small state before
  · exact step_1159 start limit small state before
  · exact step_1160 start limit small state before
  · exact step_1161 start limit small state before

end SDscan.Split.Quote.Trim
