import SShape.Split.Values.Asm

/-!
[inferred] Simplify scalar projections before whole states. This keeps proof
terms linear in the short path and avoids copying irrelevant state fields.
-- @ref LLP 0002.003#34-producers — interpret the same ISA with bounded per-field equations.
-/
namespace SShape.Split.Values.ProjectionAsm
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Asm
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

@[simp] theorem write_x (state : Arm64.State) (rd : Reg) (value : Addr) (stack : Bool) (q : Fin 31) :
    (state.writeX rd value stack).x q = if q.val = rd.toNat then value else state.x q := by
  by_cases physical : rd.toNat < 31
  · simp [State.writeX,physical]
  · have different : q.val ≠ rd.toNat := by have := q.isLt; omega
    cases stack <;> simp [State.writeX,physical,different]

@[simp] theorem cmp_imm_x (state : Arm64.State) (rn : Reg) (value : Addr) (q : Fin 31) :
    (exec (.addSub .x64 true true (31#5) rn (.imm value)) state).x q = state.x q := by rw [cmp_imm_bits]
@[simp] theorem cmp_imm_flags (state : Arm64.State) (rn : Reg) (value : Addr) :
    (exec (.addSub .x64 true true (31#5) rn (.imm value)) state).flags = cmpFlags (state.readX rn true) value := by rw [cmp_imm_bits]
@[simp] theorem cmp_reg_x (state : Arm64.State) (rn rm : Reg) (q : Fin 31) :
    (exec (.addSub .x64 true true (31#5) rn (.shifted rm .lsl 0)) state).x q = state.x q := by rw [cmp_reg_bits]
@[simp] theorem cmp_reg_flags (state : Arm64.State) (rn rm : Reg) :
    (exec (.addSub .x64 true true (31#5) rn (.shifted rm .lsl 0)) state).flags = cmpFlags (state.readX rn) (state.readX rm) := by rw [cmp_reg_bits]

@[simp] theorem select_x (state : Arm64.State) (rd : Reg) (code : BitVec 4) (q : Fin 31) :
    (exec (.select .x64 .csinc rd (31#5) (31#5) code) state).x q =
      if q.val = rd.toNat then (if condition state.flags code then 0 else 1) else state.x q := by
  rw [select_zero_bits]
  exact write_x state rd _ false q
@[simp] theorem select_flags (state : Arm64.State) (rd : Reg) (code : BitVec 4) :
    (exec (.select .x64 .csinc rd (31#5) (31#5) code) state).flags = state.flags := by
  rw [select_zero_bits]
  unfold State.writeX
  split <;> rfl

@[simp] theorem constant_x (state : Arm64.State) (rd : Reg) (imm : BitVec 16) (q : Fin 31) :
    (exec (.moveWide .x64 .movz rd imm 0) state).x q =
      if q.val = rd.toNat then imm.setWidth 64 else state.x q := by
  rw [constant_r]
  exact write_x state rd _ false q
@[simp] theorem constant_flags (state : Arm64.State) (rd : Reg) (imm : BitVec 16) :
    (exec (.moveWide .x64 .movz rd imm 0) state).flags = state.flags := by
  rw [constant_r]
  unfold State.writeX
  split <;> rfl

@[simp] theorem orr_x (state : Arm64.State) (rd rn rm : Reg) (q : Fin 31) :
    (exec (.logical .x64 .orr false rd rn (.shifted rm .lsl 0)) state).x q =
      if q.val = rd.toNat then state.readX rn ||| state.readX rm else state.x q := by
  rw [orr_reg_r]
  exact write_x state rd _ false q
@[simp] theorem orr_flags (state : Arm64.State) (rd rn rm : Reg) :
    (exec (.logical .x64 .orr false rd rn (.shifted rm .lsl 0)) state).flags = state.flags := by
  rw [orr_reg_r]
  unfold State.writeX
  split <;> rfl

@[simp] theorem data_pc (instruction : Instr) (state : Arm64.State)
    (internal : STune.Checker.internal instruction = true) : (exec instruction state).pc = state.pc+4 :=
  STune.Split.Values.sequential_pc instruction state internal

@[simp] theorem branch_pc (state : Arm64.State) (offset : Addr) :
    (exec (.branch false offset) state).pc = state.pc+offset := rfl
@[simp] theorem cond_pc (state : Arm64.State) (code : BitVec 4) (offset : Addr) :
    (exec (.branchCond code offset) state).pc = if condition state.flags code then state.pc+offset else state.pc+4 := rfl
@[simp] theorem compare_pc (state : Arm64.State) (nonzero : Bool) (r : Reg) (offset : Addr) :
    (exec (.compareBranch .x64 nonzero r offset) state).pc =
      if (state.readX r != 0) == nonzero then state.pc+offset else state.pc+4 := rfl

@[simp] theorem branch_x (state : Arm64.State) (offset : Addr) (q : Fin 31) :
    (exec (.branch false offset) state).x q = state.x q := rfl
@[simp] theorem cond_x (state : Arm64.State) (code : BitVec 4) (offset : Addr) (q : Fin 31) :
    (exec (.branchCond code offset) state).x q = state.x q := rfl
@[simp] theorem compare_x (state : Arm64.State) (nonzero : Bool) (r : Reg) (offset : Addr) (q : Fin 31) :
    (exec (.compareBranch .x64 nonzero r offset) state).x q = state.x q := rfl
@[simp] theorem branch_flags (state : Arm64.State) (offset : Addr) :
    (exec (.branch false offset) state).flags = state.flags := rfl
@[simp] theorem cond_flags (state : Arm64.State) (code : BitVec 4) (offset : Addr) :
    (exec (.branchCond code offset) state).flags = state.flags := rfl
@[simp] theorem compare_flags (state : Arm64.State) (nonzero : Bool) (r : Reg) (offset : Addr) :
    (exec (.compareBranch .x64 nonzero r offset) state).flags = state.flags := rfl

end SShape.Split.Values.ProjectionAsm
