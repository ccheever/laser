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
theorem step_1162 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1162 s) : Facts start limit (nextIndex 1162 s) (Arm64.exec (Dead.code 1162) s) := by
  have actual : Dead.code 1162 = Validator.Arm64.Instr.branch false 0x00000000000000a4#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1163 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1163 s) : Facts start limit (nextIndex 1163 s) (Arm64.exec (Dead.code 1163) s) := by
  have actual : Dead.code 1163 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0d#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1164 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1164 s) : Facts start limit (nextIndex 1164 s) (Arm64.exec (Dead.code 1164) s) := by
  have actual : Dead.code 1164 = Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00e2#16 0 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00e2#16 0) s = {s with pc := s.pc+4,x := fun r => if r.val = 1 then 226 else s.x r} := by
    change {Arm64.execMoveWide s  (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00e2#16 0 with pc := s.pc+4} = _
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

theorem step_1165 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1165 s) : Facts start limit (nextIndex 1165 s) (Arm64.exec (Dead.code 1165) s) := by
  have actual : Dead.code 1165 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000e2#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000e2#64)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 3) (226)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000e2#64) with pc := s.pc+4} = _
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

theorem step_1166 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1166 s) : Facts start limit (nextIndex 1166 s) (Arm64.exec (Dead.code 1166) s) := by
  have actual : Dead.code 1166 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x1#4 := by decide +kernel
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

theorem step_1167 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1167 s) : Facts start limit (nextIndex 1167 s) (Arm64.exec (Dead.code 1167) s) := by
  have actual : Dead.code 1167 = Validator.Arm64.Instr.branchCond 0x1#4 0x0000000000000018#64 := by decide +kernel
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

theorem step_1168 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1168 s) : Facts start limit (nextIndex 1168 s) (Arm64.exec (Dead.code 1168) s) := by
  have actual : Dead.code 1168 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0e#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1169 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1169 s) : Facts start limit (nextIndex 1169 s) (Arm64.exec (Dead.code 1169) s) := by
  have actual : Dead.code 1169 = Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x0080#16 0 := by decide +kernel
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

theorem step_1170 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1170 s) : Facts start limit (nextIndex 1170 s) (Arm64.exec (Dead.code 1170) s) := by
  have actual : Dead.code 1170 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000080#64) := by decide +kernel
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

theorem step_1171 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1171 s) : Facts start limit (nextIndex 1171 s) (Arm64.exec (Dead.code 1171) s) := by
  have actual : Dead.code 1171 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x1#4 := by decide +kernel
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

theorem step_1172 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1172 s) : Facts start limit (nextIndex 1172 s) (Arm64.exec (Dead.code 1172) s) := by
  have actual : Dead.code 1172 = Validator.Arm64.Instr.branch false 0x0000000000000004#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1173 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1173 s) : Facts start limit (nextIndex 1173 s) (Arm64.exec (Dead.code 1173) s) := by
  have actual : Dead.code 1173 = Validator.Arm64.Instr.branchCond 0x1#4 0x0000000000000078#64 := by decide +kernel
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

theorem step_1174 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1174 s) : Facts start limit (nextIndex 1174 s) (Arm64.exec (Dead.code 1174) s) := by
  have actual : Dead.code 1174 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1175 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1175 s) : Facts start limit (nextIndex 1175 s) (Arm64.exec (Dead.code 1175) s) := by
  have actual : Dead.code 1175 = Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x0080#16 0 := by decide +kernel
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

theorem step_1176 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1176 s) : Facts start limit (nextIndex 1176 s) (Arm64.exec (Dead.code 1176) s) := by
  have actual : Dead.code 1176 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000080#64) := by decide +kernel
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

theorem step_1177 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1177 s) : Facts start limit (nextIndex 1177 s) (Arm64.exec (Dead.code 1177) s) := by
  have actual : Dead.code 1177 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x3#4 := by decide +kernel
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

theorem step_1178 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1178 s) : Facts start limit (nextIndex 1178 s) (Arm64.exec (Dead.code 1178) s) := by
  have actual : Dead.code 1178 = Validator.Arm64.Instr.branchCond 0x3#4 0x0000000000000018#64 := by decide +kernel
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

theorem step_1179 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1179 s) : Facts start limit (nextIndex 1179 s) (Arm64.exec (Dead.code 1179) s) := by
  have actual : Dead.code 1179 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1180 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1180 s) : Facts start limit (nextIndex 1180 s) (Arm64.exec (Dead.code 1180) s) := by
  have actual : Dead.code 1180 = Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x008a#16 0 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x008a#16 0) s = {s with pc := s.pc+4,x := fun r => if r.val = 1 then 138 else s.x r} := by
    change {Arm64.execMoveWide s  (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x008a#16 0 with pc := s.pc+4} = _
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

theorem step_1181 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1181 s) : Facts start limit (nextIndex 1181 s) (Arm64.exec (Dead.code 1181) s) := by
  have actual : Dead.code 1181 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x000000000000008a#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x000000000000008a#64)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 3) (138)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x000000000000008a#64) with pc := s.pc+4} = _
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

theorem step_1182 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1182 s) : Facts start limit (nextIndex 1182 s) (Arm64.exec (Dead.code 1182) s) := by
  have actual : Dead.code 1182 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x8#4 := by decide +kernel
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

theorem step_1183 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1183 s) : Facts start limit (nextIndex 1183 s) (Arm64.exec (Dead.code 1183) s) := by
  have actual : Dead.code 1183 = Validator.Arm64.Instr.branch false 0x0000000000000004#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1184 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1184 s) : Facts start limit (nextIndex 1184 s) (Arm64.exec (Dead.code 1184) s) := by
  have actual : Dead.code 1184 = Validator.Arm64.Instr.compareBranch (Validator.Arm64.Width.x64) false 0x04#5 0x0000000000000008#64 := by decide +kernel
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

theorem step_1185 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1185 s) : Facts start limit (nextIndex 1185 s) (Arm64.exec (Dead.code 1185) s) := by
  have actual : Dead.code 1185 = Validator.Arm64.Instr.branch false 0x0000000000000014#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1186 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1186 s) : Facts start limit (nextIndex 1186 s) (Arm64.exec (Dead.code 1186) s) := by
  have actual : Dead.code 1186 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1187 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1187 s) : Facts start limit (nextIndex 1187 s) (Arm64.exec (Dead.code 1187) s) := by
  have actual : Dead.code 1187 = Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00a8#16 0 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00a8#16 0) s = {s with pc := s.pc+4,x := fun r => if r.val = 1 then 168 else s.x r} := by
    change {Arm64.execMoveWide s  (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00a8#16 0 with pc := s.pc+4} = _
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

theorem step_1188 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1188 s) : Facts start limit (nextIndex 1188 s) (Arm64.exec (Dead.code 1188) s) := by
  have actual : Dead.code 1188 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000a8#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000a8#64)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 3) (168)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000a8#64) with pc := s.pc+4} = _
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

theorem step_1189 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1189 s) : Facts start limit (nextIndex 1189 s) (Arm64.exec (Dead.code 1189) s) := by
  have actual : Dead.code 1189 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x1#4 := by decide +kernel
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

theorem step_1190 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1190 s) : Facts start limit (nextIndex 1190 s) (Arm64.exec (Dead.code 1190) s) := by
  have actual : Dead.code 1190 = Validator.Arm64.Instr.compareBranch (Validator.Arm64.Width.x64) false 0x04#5 0x0000000000000008#64 := by decide +kernel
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

theorem step_1191 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1191 s) : Facts start limit (nextIndex 1191 s) (Arm64.exec (Dead.code 1191) s) := by
  have actual : Dead.code 1191 = Validator.Arm64.Instr.branch false 0x0000000000000014#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1192 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1192 s) : Facts start limit (nextIndex 1192 s) (Arm64.exec (Dead.code 1192) s) := by
  have actual : Dead.code 1192 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1193 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1193 s) : Facts start limit (nextIndex 1193 s) (Arm64.exec (Dead.code 1193) s) := by
  have actual : Dead.code 1193 = Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00a9#16 0 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00a9#16 0) s = {s with pc := s.pc+4,x := fun r => if r.val = 1 then 169 else s.x r} := by
    change {Arm64.execMoveWide s  (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00a9#16 0 with pc := s.pc+4} = _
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

theorem chunk_3 (i : Nat) (lo : 1162 ≤ i) (hi : i < 1194)
    (start limit : Nat) (small : start+3 < 2^64) (state : Arm64.State)
    (before : Facts start limit i state) : Facts start limit (nextIndex i state) (Arm64.exec (Dead.code i) state) := by
  have options : i = 1162 ∨ i = 1163 ∨ i = 1164 ∨ i = 1165 ∨ i = 1166 ∨ i = 1167 ∨ i = 1168 ∨ i = 1169 ∨ i = 1170 ∨ i = 1171 ∨ i = 1172 ∨ i = 1173 ∨ i = 1174 ∨ i = 1175 ∨ i = 1176 ∨ i = 1177 ∨ i = 1178 ∨ i = 1179 ∨ i = 1180 ∨ i = 1181 ∨ i = 1182 ∨ i = 1183 ∨ i = 1184 ∨ i = 1185 ∨ i = 1186 ∨ i = 1187 ∨ i = 1188 ∨ i = 1189 ∨ i = 1190 ∨ i = 1191 ∨ i = 1192 ∨ i = 1193 := by omega
  rcases options with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact step_1162 start limit small state before
  · exact step_1163 start limit small state before
  · exact step_1164 start limit small state before
  · exact step_1165 start limit small state before
  · exact step_1166 start limit small state before
  · exact step_1167 start limit small state before
  · exact step_1168 start limit small state before
  · exact step_1169 start limit small state before
  · exact step_1170 start limit small state before
  · exact step_1171 start limit small state before
  · exact step_1172 start limit small state before
  · exact step_1173 start limit small state before
  · exact step_1174 start limit small state before
  · exact step_1175 start limit small state before
  · exact step_1176 start limit small state before
  · exact step_1177 start limit small state before
  · exact step_1178 start limit small state before
  · exact step_1179 start limit small state before
  · exact step_1180 start limit small state before
  · exact step_1181 start limit small state before
  · exact step_1182 start limit small state before
  · exact step_1183 start limit small state before
  · exact step_1184 start limit small state before
  · exact step_1185 start limit small state before
  · exact step_1186 start limit small state before
  · exact step_1187 start limit small state before
  · exact step_1188 start limit small state before
  · exact step_1189 start limit small state before
  · exact step_1190 start limit small state before
  · exact step_1191 start limit small state before
  · exact step_1192 start limit small state before
  · exact step_1193 start limit small state before

end SDscan.Split.Quote.Trim
