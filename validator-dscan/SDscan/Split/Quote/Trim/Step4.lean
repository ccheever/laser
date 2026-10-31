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
theorem step_1194 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1194 s) : Facts start limit (nextIndex 1194 s) (Arm64.exec (Dead.code 1194) s) := by
  have actual : Dead.code 1194 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000a9#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000a9#64)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 3) (169)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000a9#64) with pc := s.pc+4} = _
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

theorem step_1195 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1195 s) : Facts start limit (nextIndex 1195 s) (Arm64.exec (Dead.code 1195) s) := by
  have actual : Dead.code 1195 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x1#4 := by decide +kernel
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

theorem step_1196 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1196 s) : Facts start limit (nextIndex 1196 s) (Arm64.exec (Dead.code 1196) s) := by
  have actual : Dead.code 1196 = Validator.Arm64.Instr.compareBranch (Validator.Arm64.Width.x64) false 0x04#5 0x0000000000000008#64 := by decide +kernel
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

theorem step_1197 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1197 s) : Facts start limit (nextIndex 1197 s) (Arm64.exec (Dead.code 1197) s) := by
  have actual : Dead.code 1197 = Validator.Arm64.Instr.branch false 0x0000000000000014#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1198 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1198 s) : Facts start limit (nextIndex 1198 s) (Arm64.exec (Dead.code 1198) s) := by
  have actual : Dead.code 1198 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1199 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1199 s) : Facts start limit (nextIndex 1199 s) (Arm64.exec (Dead.code 1199) s) := by
  have actual : Dead.code 1199 = Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00af#16 0 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00af#16 0) s = {s with pc := s.pc+4,x := fun r => if r.val = 1 then 175 else s.x r} := by
    change {Arm64.execMoveWide s  (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00af#16 0 with pc := s.pc+4} = _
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

theorem step_1200 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1200 s) : Facts start limit (nextIndex 1200 s) (Arm64.exec (Dead.code 1200) s) := by
  have actual : Dead.code 1200 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000af#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000af#64)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 3) (175)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000af#64) with pc := s.pc+4} = _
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

theorem step_1201 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1201 s) : Facts start limit (nextIndex 1201 s) (Arm64.exec (Dead.code 1201) s) := by
  have actual : Dead.code 1201 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x1#4 := by decide +kernel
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

theorem step_1202 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1202 s) : Facts start limit (nextIndex 1202 s) (Arm64.exec (Dead.code 1202) s) := by
  have actual : Dead.code 1202 = Validator.Arm64.Instr.branch false 0x0000000000000004#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1203 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1203 s) : Facts start limit (nextIndex 1203 s) (Arm64.exec (Dead.code 1203) s) := by
  have actual : Dead.code 1203 = Validator.Arm64.Instr.compareBranch (Validator.Arm64.Width.x64) false 0x04#5 0x0000000000000008#64 := by decide +kernel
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

theorem step_1204 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1204 s) : Facts start limit (nextIndex 1204 s) (Arm64.exec (Dead.code 1204) s) := by
  have actual : Dead.code 1204 = Validator.Arm64.Instr.branch false 0x0000000000000044#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1205 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1205 s) : Facts start limit (nextIndex 1205 s) (Arm64.exec (Dead.code 1205) s) := by
  have actual : Dead.code 1205 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0d#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1206 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1206 s) : Facts start limit (nextIndex 1206 s) (Arm64.exec (Dead.code 1206) s) := by
  have actual : Dead.code 1206 = Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00e2#16 0 := by decide +kernel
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

theorem step_1207 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1207 s) : Facts start limit (nextIndex 1207 s) (Arm64.exec (Dead.code 1207) s) := by
  have actual : Dead.code 1207 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000e2#64) := by decide +kernel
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

theorem step_1208 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1208 s) : Facts start limit (nextIndex 1208 s) (Arm64.exec (Dead.code 1208) s) := by
  have actual : Dead.code 1208 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x1#4 := by decide +kernel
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

theorem step_1209 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1209 s) : Facts start limit (nextIndex 1209 s) (Arm64.exec (Dead.code 1209) s) := by
  have actual : Dead.code 1209 = Validator.Arm64.Instr.branchCond 0x1#4 0x0000000000000018#64 := by decide +kernel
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

theorem step_1210 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1210 s) : Facts start limit (nextIndex 1210 s) (Arm64.exec (Dead.code 1210) s) := by
  have actual : Dead.code 1210 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0e#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1211 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1211 s) : Facts start limit (nextIndex 1211 s) (Arm64.exec (Dead.code 1211) s) := by
  have actual : Dead.code 1211 = Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x0081#16 0 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x0081#16 0) s = {s with pc := s.pc+4,x := fun r => if r.val = 1 then 129 else s.x r} := by
    change {Arm64.execMoveWide s  (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x0081#16 0 with pc := s.pc+4} = _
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

theorem step_1212 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1212 s) : Facts start limit (nextIndex 1212 s) (Arm64.exec (Dead.code 1212) s) := by
  have actual : Dead.code 1212 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000081#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000081#64)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 3) (129)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x0000000000000081#64) with pc := s.pc+4} = _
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

theorem step_1213 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1213 s) : Facts start limit (nextIndex 1213 s) (Arm64.exec (Dead.code 1213) s) := by
  have actual : Dead.code 1213 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x1#4 := by decide +kernel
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

theorem step_1214 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1214 s) : Facts start limit (nextIndex 1214 s) (Arm64.exec (Dead.code 1214) s) := by
  have actual : Dead.code 1214 = Validator.Arm64.Instr.branch false 0x0000000000000004#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1215 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1215 s) : Facts start limit (nextIndex 1215 s) (Arm64.exec (Dead.code 1215) s) := by
  have actual : Dead.code 1215 = Validator.Arm64.Instr.branchCond 0x1#4 0x0000000000000018#64 := by decide +kernel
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

theorem step_1216 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1216 s) : Facts start limit (nextIndex 1216 s) (Arm64.exec (Dead.code 1216) s) := by
  have actual : Dead.code 1216 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0c#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1217 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1217 s) : Facts start limit (nextIndex 1217 s) (Arm64.exec (Dead.code 1217) s) := by
  have actual : Dead.code 1217 = Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x009f#16 0 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x009f#16 0) s = {s with pc := s.pc+4,x := fun r => if r.val = 1 then 159 else s.x r} := by
    change {Arm64.execMoveWide s  (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x009f#16 0 with pc := s.pc+4} = _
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

theorem step_1218 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1218 s) : Facts start limit (nextIndex 1218 s) (Arm64.exec (Dead.code 1218) s) := by
  have actual : Dead.code 1218 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x000000000000009f#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x000000000000009f#64)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 3) (159)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x000000000000009f#64) with pc := s.pc+4} = _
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

theorem step_1219 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1219 s) : Facts start limit (nextIndex 1219 s) (Arm64.exec (Dead.code 1219) s) := by
  have actual : Dead.code 1219 = Validator.Arm64.Instr.select (Validator.Arm64.Width.x64) (Validator.Arm64.Select.csinc) 0x04#5 0x1f#5 0x1f#5 0x1#4 := by decide +kernel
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

theorem step_1220 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1220 s) : Facts start limit (nextIndex 1220 s) (Arm64.exec (Dead.code 1220) s) := by
  have actual : Dead.code 1220 = Validator.Arm64.Instr.branch false 0x0000000000000004#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1221 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1221 s) : Facts start limit (nextIndex 1221 s) (Arm64.exec (Dead.code 1221) s) := by
  have actual : Dead.code 1221 = Validator.Arm64.Instr.compareBranch (Validator.Arm64.Width.x64) false 0x04#5 0x0000000000000008#64 := by decide +kernel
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

theorem step_1222 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1222 s) : Facts start limit (nextIndex 1222 s) (Arm64.exec (Dead.code 1222) s) := by
  have actual : Dead.code 1222 = Validator.Arm64.Instr.branch false 0x0000000000000044#64 := by decide +kernel
  all_goals unfold nextIndex
  all_goals rw [actual]
  all_goals clear actual
  all_goals simp_all +instances [Facts,lower,alias3,
      SShape.Split.Memory.Classifiers.condition0,SShape.Split.Memory.Classifiers.condition1,
      SShape.Split.Memory.Classifiers.condition2,SShape.Split.Memory.Classifiers.condition3,
      SShape.Split.Memory.Classifiers.condition8,SShape.Split.Memory.Classifiers.condition9,
      BitVec.ule_eq_decide,BitVec.le_def,BitVec.lt_def,Arm64.exec,Arm64.State.read,Arm64.State.readX,Arm64.Width.bits,show (0 : Fin 31).val = 0 from rfl,show (3 : Fin 31).val = 3 from rfl,show (4 : Fin 31).val = 4 from rfl,show (9 : Fin 31).val = 9 from rfl,show (11 : Fin 31).val = 11 from rfl]
  all_goals first | bv_omega | (split <;> simp_all <;> bv_omega)

theorem step_1223 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1223 s) : Facts start limit (nextIndex 1223 s) (Arm64.exec (Dead.code 1223) s) := by
  have actual : Dead.code 1223 = Validator.Arm64.Instr.logical   (Validator.Arm64.Width.x64)   (Validator.Arm64.Logic.orr)   false   0x03#5   0x1f#5   (Validator.Arm64.Operand.shifted 0x0d#5 (Validator.Arm64.Shift.lsl) 0) := by decide +kernel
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

theorem step_1224 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1224 s) : Facts start limit (nextIndex 1224 s) (Arm64.exec (Dead.code 1224) s) := by
  have actual : Dead.code 1224 = Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00e3#16 0 := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.moveWide (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00e3#16 0) s = {s with pc := s.pc+4,x := fun r => if r.val = 1 then 227 else s.x r} := by
    change {Arm64.execMoveWide s  (Validator.Arm64.Width.x64) (Validator.Arm64.MoveWide.movz) 0x01#5 0x00e3#16 0 with pc := s.pc+4} = _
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

theorem step_1225 (start limit : Nat) (small : start+3 < 2^64) (s : Arm64.State)
    (before : Facts start limit 1225 s) : Facts start limit (nextIndex 1225 s) (Arm64.exec (Dead.code 1225) s) := by
  have actual : Dead.code 1225 = Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000e3#64) := by decide +kernel
  have executed : Arm64.exec (Validator.Arm64.Instr.addSub   (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000e3#64)) s = {s with pc := s.pc+4,flags := quoteFlags (s.x 3) (227)} := by
    change {Arm64.execAdd s    (Validator.Arm64.Width.x64)   true   true   0x1f#5   0x03#5   (Validator.Arm64.Operand.imm 0x00000000000000e3#64) with pc := s.pc+4} = _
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

theorem chunk_4 (i : Nat) (lo : 1194 ≤ i) (hi : i < 1226)
    (start limit : Nat) (small : start+3 < 2^64) (state : Arm64.State)
    (before : Facts start limit i state) : Facts start limit (nextIndex i state) (Arm64.exec (Dead.code i) state) := by
  have options : i = 1194 ∨ i = 1195 ∨ i = 1196 ∨ i = 1197 ∨ i = 1198 ∨ i = 1199 ∨ i = 1200 ∨ i = 1201 ∨ i = 1202 ∨ i = 1203 ∨ i = 1204 ∨ i = 1205 ∨ i = 1206 ∨ i = 1207 ∨ i = 1208 ∨ i = 1209 ∨ i = 1210 ∨ i = 1211 ∨ i = 1212 ∨ i = 1213 ∨ i = 1214 ∨ i = 1215 ∨ i = 1216 ∨ i = 1217 ∨ i = 1218 ∨ i = 1219 ∨ i = 1220 ∨ i = 1221 ∨ i = 1222 ∨ i = 1223 ∨ i = 1224 ∨ i = 1225 := by omega
  rcases options with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  · exact step_1194 start limit small state before
  · exact step_1195 start limit small state before
  · exact step_1196 start limit small state before
  · exact step_1197 start limit small state before
  · exact step_1198 start limit small state before
  · exact step_1199 start limit small state before
  · exact step_1200 start limit small state before
  · exact step_1201 start limit small state before
  · exact step_1202 start limit small state before
  · exact step_1203 start limit small state before
  · exact step_1204 start limit small state before
  · exact step_1205 start limit small state before
  · exact step_1206 start limit small state before
  · exact step_1207 start limit small state before
  · exact step_1208 start limit small state before
  · exact step_1209 start limit small state before
  · exact step_1210 start limit small state before
  · exact step_1211 start limit small state before
  · exact step_1212 start limit small state before
  · exact step_1213 start limit small state before
  · exact step_1214 start limit small state before
  · exact step_1215 start limit small state before
  · exact step_1216 start limit small state before
  · exact step_1217 start limit small state before
  · exact step_1218 start limit small state before
  · exact step_1219 start limit small state before
  · exact step_1220 start limit small state before
  · exact step_1221 start limit small state before
  · exact step_1222 start limit small state before
  · exact step_1223 start limit small state before
  · exact step_1224 start limit small state before
  · exact step_1225 start limit small state before

end SDscan.Split.Quote.Trim
