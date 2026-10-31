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
theorem step_1098 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1098 s) : Facts start limit (nextIndex 1098 s) (Arm64.exec (Dead.code 1098) s) := by
  have actual : Dead.code 1098 = Validator.Arm64.Instr.branch false 0x0000000000000004#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1099 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1099 s) : Facts start limit (nextIndex 1099 s) (Arm64.exec (Dead.code 1099) s) := by
  have actual : Dead.code 1099 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0b#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1100 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1100 s) : Facts start limit (nextIndex 1100 s) (Arm64.exec (Dead.code 1100) s) := by
  have actual : Dead.code 1100 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x04#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x09#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1101 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1101 s) : Facts start limit (nextIndex 1101 s) (Arm64.exec (Dead.code 1101) s) := by
  have actual : Dead.code 1101 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   false   false   0x00#5   0x04#5   (Validator.Arm64.Operand.imm 0x0000000000000002#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   false   false   0x00#5   0x04#5   (Validator.Arm64.Operand.imm 0x0000000000000002#64)) s = {s with pc := s.pc+4,x := fun r => if r.val = 0 then (s.x 4+(2)) else s.x r} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   false   false   0x00#5   0x04#5   (Validator.Arm64.Operand.imm 0x0000000000000002#64) with pc := s.pc+4} = _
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

theorem step_1102 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1102 s) : Facts start limit (nextIndex 1102 s) (Arm64.exec (Dead.code 1102) s) := by
  have actual : Dead.code 1102 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x04#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x00#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1103 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1103 s) : Facts start limit (nextIndex 1103 s) (Arm64.exec (Dead.code 1103) s) := by
  have actual : Dead.code 1103 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.shifted 0x04#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1104 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1104 s) : Facts start limit (nextIndex 1104 s) (Arm64.exec (Dead.code 1104) s) := by
  have actual : Dead.code 1104 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x3#4 := by decide +kernel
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

theorem step_1105 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1105 s) : Facts start limit (nextIndex 1105 s) (Arm64.exec (Dead.code 1105) s) := by
  have actual : Dead.code 1105 = Validator.Arm64.Instr.branchCond 0x3#4 0x0000000000000024#64 := by decide +kernel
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

theorem step_1106 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1106 s) : Facts start limit (nextIndex 1106 s) (Arm64.exec (Dead.code 1106) s) := by
  have actual : Dead.code 1106 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0b#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1107 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1107 s) : Facts start limit (nextIndex 1107 s) (Arm64.exec (Dead.code 1107) s) := by
  have actual : Dead.code 1107 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   false   0x00#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000002#64) := by decide +kernel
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

theorem step_1108 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1108 s) : Facts start limit (nextIndex 1108 s) (Arm64.exec (Dead.code 1108) s) := by
  have actual : Dead.code 1108 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x00#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1109 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1109 s) : Facts start limit (nextIndex 1109 s) (Arm64.exec (Dead.code 1109) s) := by
  have actual : Dead.code 1109 = Validator.Arm64.Instr.memory   true   (Validator.Arm64.Size.x)   0x01#5   0x06#5   (Validator.Arm64.Address.offset 0x0000000000000440#64) := by decide +kernel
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

theorem step_1110 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1110 s) : Facts start limit (nextIndex 1110 s) (Arm64.exec (Dead.code 1110) s) := by
  have actual : Dead.code 1110 = Validator.Arm64.Instr.memory   true   (Validator.Arm64.Size.b)   0x03#5   0x01#5   (Validator.Arm64.Address.reg 0x03#5 (Validator.Arm64.Extend.uxtx) 0) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.memory   true   (Validator.Arm64.Size.b)   0x03#5   0x01#5   (Validator.Arm64.Address.reg 0x03#5 (Validator.Arm64.Extend.uxtx) 0)) s = {s with pc := s.pc+4,x := fun r => if r.val = 3 then ((s.mem.readLE (s.x 1+s.x 3) 1).setWidth 64) else s.x r} := by
    change {Arm64.execMemory s    true   (Validator.Arm64.Size.b)   0x03#5   0x01#5   (Validator.Arm64.Address.reg 0x03#5 (Validator.Arm64.Extend.uxtx) 0) with pc := s.pc+4} = _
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

theorem step_1111 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1111 s) : Facts start limit (nextIndex 1111 s) (Arm64.exec (Dead.code 1111) s) := by
  have actual : Dead.code 1111 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000c2#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000c2#64)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 3) (194)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000c2#64) with pc := s.pc+4} = _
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

theorem step_1112 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1112 s) : Facts start limit (nextIndex 1112 s) (Arm64.exec (Dead.code 1112) s) := by
  have actual : Dead.code 1112 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x1#4 := by decide +kernel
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

theorem step_1113 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1113 s) : Facts start limit (nextIndex 1113 s) (Arm64.exec (Dead.code 1113) s) := by
  have actual : Dead.code 1113 = Validator.Arm64.Instr.branch false 0x0000000000000004#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1114 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1114 s) : Facts start limit (nextIndex 1114 s) (Arm64.exec (Dead.code 1114) s) := by
  have actual : Dead.code 1114 = Validator.Arm64.Instr.compareBranch (Validator.Arm64.Width.x64) false 0x04#5 0x0000000000000028#64 := by decide +kernel
  cases chosen : (s.read .x64 4 != 0) == false
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1115 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1115 s) : Facts start limit (nextIndex 1115 s) (Arm64.exec (Dead.code 1115) s) := by
  have actual : Dead.code 1115 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1116 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1116 s) : Facts start limit (nextIndex 1116 s) (Arm64.exec (Dead.code 1116) s) := by
  have actual : Dead.code 1116 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000085#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000085#64)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 3) (133)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000085#64) with pc := s.pc+4} = _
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

theorem step_1117 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1117 s) : Facts start limit (nextIndex 1117 s) (Arm64.exec (Dead.code 1117) s) := by
  have actual : Dead.code 1117 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x1#4 := by decide +kernel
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

theorem step_1118 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1118 s) : Facts start limit (nextIndex 1118 s) (Arm64.exec (Dead.code 1118) s) := by
  have actual : Dead.code 1118 = Validator.Arm64.Instr.branchCond 0x1#4 0x0000000000000008#64 := by decide +kernel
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

theorem step_1119 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1119 s) : Facts start limit (nextIndex 1119 s) (Arm64.exec (Dead.code 1119) s) := by
  have actual : Dead.code 1119 = Validator.Arm64.Instr.branch false 0x0000000000000010#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1120 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1120 s) : Facts start limit (nextIndex 1120 s) (Arm64.exec (Dead.code 1120) s) := by
  have actual : Dead.code 1120 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1121 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1121 s) : Facts start limit (nextIndex 1121 s) (Arm64.exec (Dead.code 1121) s) := by
  have actual : Dead.code 1121 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000a0#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000a0#64)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 3) (160)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000a0#64) with pc := s.pc+4} = _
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

theorem step_1122 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1122 s) : Facts start limit (nextIndex 1122 s) (Arm64.exec (Dead.code 1122) s) := by
  have actual : Dead.code 1122 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x1#4 := by decide +kernel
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

theorem step_1123 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1123 s) : Facts start limit (nextIndex 1123 s) (Arm64.exec (Dead.code 1123) s) := by
  have actual : Dead.code 1123 = Validator.Arm64.Instr.branch false 0x0000000000000004#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1124 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1124 s) : Facts start limit (nextIndex 1124 s) (Arm64.exec (Dead.code 1124) s) := by
  have actual : Dead.code 1124 = Validator.Arm64.Instr.compareBranch (Validator.Arm64.Width.x64) false 0x04#5 0x0000000000000014#64 := by decide +kernel
  cases chosen : (s.read .x64 4 != 0) == false
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1125 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1125 s) : Facts start limit (nextIndex 1125 s) (Arm64.exec (Dead.code 1125) s) := by
  have actual : Dead.code 1125 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0b#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1126 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1126 s) : Facts start limit (nextIndex 1126 s) (Arm64.exec (Dead.code 1126) s) := by
  have actual : Dead.code 1126 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   false   0x0b#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000002#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   false   0x0b#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000002#64)) s = {s with pc := s.pc+4,x := fun r => if r.val = 11 then (s.x 3-(2)) else s.x r} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   false   0x0b#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000002#64) with pc := s.pc+4} = _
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

theorem step_1127 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1127 s) : Facts start limit (nextIndex 1127 s) (Arm64.exec (Dead.code 1127) s) := by
  have actual : Dead.code 1127 = Validator.Arm64.Instr.branch false 0xffffffffffffff0c#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1128 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1128 s) : Facts start limit (nextIndex 1128 s) (Arm64.exec (Dead.code 1128) s) := by
  have actual : Dead.code 1128 = Validator.Arm64.Instr.branch false 0x0000000000000004#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1129 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1129 s) : Facts start limit (nextIndex 1129 s) (Arm64.exec (Dead.code 1129) s) := by
  have actual : Dead.code 1129 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0b#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem chunk_1 (i : Nat) (lo : 1098 ≤ i) (hi : i < 1130)
    (start limit : Nat) (small : start+3 < 2^64) (state : Arm64.State)
    (before : Facts start limit i state) : Facts start limit (nextIndex i state) (Arm64.exec (Dead.code i) state) := by
  have options : i = 1098 ∨ i = 1099 ∨ i = 1100 ∨ i = 1101 ∨ i = 1102 ∨ i = 1103 ∨ i = 1104 ∨ i = 1105 ∨ i = 1106 ∨ i = 1107 ∨ i = 1108 ∨ i = 1109 ∨ i = 1110 ∨ i = 1111 ∨ i = 1112 ∨ i = 1113 ∨ i = 1114 ∨ i = 1115 ∨ i = 1116 ∨ i = 1117 ∨ i = 1118 ∨ i = 1119 ∨ i = 1120 ∨ i = 1121 ∨ i = 1122 ∨ i = 1123 ∨ i = 1124 ∨ i = 1125 ∨ i = 1126 ∨ i = 1127 ∨ i = 1128 ∨ i = 1129 := by omega
  rcases options with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact step_1098 start limit small state before
  · exact step_1099 start limit small state before
  · exact step_1100 start limit small state before
  · exact step_1101 start limit small state before
  · exact step_1102 start limit small state before
  · exact step_1103 start limit small state before
  · exact step_1104 start limit small state before
  · exact step_1105 start limit small state before
  · exact step_1106 start limit small state before
  · exact step_1107 start limit small state before
  · exact step_1108 start limit small state before
  · exact step_1109 start limit small state before
  · exact step_1110 start limit small state before
  · exact step_1111 start limit small state before
  · exact step_1112 start limit small state before
  · exact step_1113 start limit small state before
  · exact step_1114 start limit small state before
  · exact step_1115 start limit small state before
  · exact step_1116 start limit small state before
  · exact step_1117 start limit small state before
  · exact step_1118 start limit small state before
  · exact step_1119 start limit small state before
  · exact step_1120 start limit small state before
  · exact step_1121 start limit small state before
  · exact step_1122 start limit small state before
  · exact step_1123 start limit small state before
  · exact step_1124 start limit small state before
  · exact step_1125 start limit small state before
  · exact step_1126 start limit small state before
  · exact step_1127 start limit small state before
  · exact step_1128 start limit small state before
  · exact step_1129 start limit small state before

end SDscan.Split.Quote.Trim
