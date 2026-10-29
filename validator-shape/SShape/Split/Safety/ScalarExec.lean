import SShape.Split.Safety.Predicates

-- @ref LLP 0002.003#34-producers — expose the exact scalar forms used in the five fused CFGs.
namespace SShape.Split.Safety
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

@[simp] theorem exec_cmp_imm (s : State) (rn : Reg) (value : Addr) :
    exec (.addSub .x64 true true (31#5) rn (.imm value)) s =
      {s with flags := subFlags (s.readX rn true) value, pc := s.pc+4} := by
  change {execAdd s .x64 true true (31#5) rn (.imm value) with pc := s.pc+4} = _
  simp [execAdd,operand,State.read,State.write,State.writeX,subFlags,Arm64.Width.bits]

@[simp] theorem exec_cmp_reg (s : State) (rn rm : Reg) :
    exec (.addSub .x64 true true (31#5) rn (.shifted rm .lsl 0)) s =
      {s with flags := subFlags (s.readX rn) (s.readX rm), pc := s.pc+4} := by
  change {execAdd s .x64 true true (31#5) rn (.shifted rm .lsl 0) with pc := s.pc+4} = _
  simp [execAdd,operand,shift,State.read,State.write,State.writeX,subFlags,Arm64.Width.bits]

@[simp] theorem exec_sub_imm (s : State) (rd rn : Reg) (value : Addr) :
    exec (.addSub .x64 true false rd rn (.imm value)) s =
      {s.writeX rd (s.readX rn true-value) true with pc := s.pc+4} := by
  change {execAdd s .x64 true false rd rn (.imm value) with pc := s.pc+4} = _
  simp [execAdd,operand,State.read,State.write,subtract_value,Arm64.Width.bits]

@[simp] theorem exec_cset (s : State) (rd : Reg) (cond : BitVec 4) :
    exec (.select .x64 .csinc rd (31#5) (31#5) cond) s =
      {s.writeX rd (if condition s.flags cond then 0 else 1) with pc := s.pc+4} := by
  change {s.write .x64 rd (if condition s.flags cond then s.read .x64 31 else s.read .x64 31+1) with pc := s.pc+4} = _
  simp [State.read,State.readX,State.write,Arm64.Width.bits]

@[simp] theorem exec_or_imm (s : State) (rd rn : Reg) (value : Addr) :
    exec (.logical .x64 .orr false rd rn (.imm value)) s =
      {s.writeX rd (s.readX rn ||| value) true with pc := s.pc+4} := by
  change {execLogical s .x64 .orr false rd rn (.imm value) with pc := s.pc+4} = _
  simp [execLogical,State.read,State.write,operand,Arm64.Width.bits,show (Logic.orr != Logic.ands) = true by decide]

@[simp] theorem exec_or_reg (s : State) (rd rn rm : Reg) :
    exec (.logical .x64 .orr false rd rn (.shifted rm .lsl 0)) s =
      {s.writeX rd (s.readX rn ||| s.readX rm) with pc := s.pc+4} := by
  change {execLogical s .x64 .orr false rd rn (.shifted rm .lsl 0) with pc := s.pc+4} = _
  simp [execLogical,State.read,State.write,operand,shift,Arm64.Width.bits]

@[simp] theorem exec_move (s : State) (rd : Reg) (value : BitVec 16) :
    exec (.moveWide .x64 .movz rd value 0) s =
      {s.writeX rd (value.setWidth 64) with pc := s.pc+4} := by
  change {execMoveWide s .x64 .movz rd value 0 with pc := s.pc+4} = _
  simp [execMoveWide,State.write,Arm64.Width.bits]

@[simp] theorem exec_jump (s : State) (offset : Addr) :
    exec (.branch false offset) s = {s with pc := s.pc+offset} := rfl
@[simp] theorem exec_conditional (s : State) (cond : BitVec 4) (offset : Addr) :
    exec (.branchCond cond offset) s = {s with pc := if condition s.flags cond then s.pc+offset else s.pc+4} := rfl
@[simp] theorem exec_compare (s : State) (nonzero : Bool) (register : Reg) (offset : Addr) :
    exec (.compareBranch .x64 nonzero register offset) s =
      {s with pc := if (s.readX register != 0) == nonzero then s.pc+offset else s.pc+4} := by
  simp [exec,State.read,Arm64.Width.bits]

macro "region_next" : tactic => `(tactic| first
  | rw [exec_cmp_imm]
  | rw [exec_cmp_reg]
  | rw [exec_sub_imm]
  | rw [exec_cset]
  | rw [exec_or_imm]
  | rw [exec_or_reg]
  | rw [exec_move]
  | rw [exec_jump]
  | rw [exec_conditional]
  | rw [exec_compare])

end SShape.Split.Safety
