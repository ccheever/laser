import SShape.Split.Values.Scalar

/-!
[inferred] Small equations expose the exact scalar forms in the five changed
regions. Comparisons use the existing arithmetic proof of Arm's NZCV flags.
-- @ref LLP 0002.003#34-producers — reason about actual ISA execution without native proof evaluation.
-/
namespace SShape.Split.Values.Asm
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def cmpFlags (a b : Addr) : Flags := (addWithCarry a (~~~b) true).2

@[simp] theorem cond0 (a b : Addr) : condition (cmpFlags a b) 0 = (a == b) :=
  Recipe.comparison_condition .eq .unsigned a b (by simp)
@[simp] theorem cond1 (a b : Addr) : condition (cmpFlags a b) 1 = (a != b) :=
  Recipe.comparison_condition .ne .unsigned a b (by simp)
@[simp] theorem cond2 (a b : Addr) : condition (cmpFlags a b) 2 = decide (b.toNat ≤ a.toNat) :=
  Recipe.comparison_condition .ge .unsigned a b (by simp)
@[simp] theorem cond3 (a b : Addr) : condition (cmpFlags a b) 3 = decide (a.toNat < b.toNat) :=
  Recipe.comparison_condition .lt .unsigned a b (by simp)
@[simp] theorem cond8 (a b : Addr) : condition (cmpFlags a b) 8 = decide (b.toNat < a.toNat) :=
  Recipe.comparison_condition .gt .unsigned a b (by simp)
@[simp] theorem cond9 (a b : Addr) : condition (cmpFlags a b) 9 = decide (a.toNat ≤ b.toNat) :=
  Recipe.comparison_condition .le .unsigned a b (by simp)

@[simp] theorem cmp_imm (state : Arm64.State) (rn : Fin 31) (value : Addr) :
    exec (.addSub .x64 true true 31 (Recipe.reg rn) (.imm value)) state =
      {state with flags := cmpFlags (state.x rn) value,pc := state.pc+4} := by
  simp [execAdd,State.read,State.write,Arm64.Width.bits,State.readX,State.writeX,operand,cmpFlags]

@[simp] theorem cmp_reg (state : Arm64.State) (rn rm : Fin 31) :
    exec (.addSub .x64 true true 31 (Recipe.reg rn) (.shifted (Recipe.reg rm) .lsl 0)) state =
      {state with flags := cmpFlags (state.x rn) (state.x rm),pc := state.pc+4} := by
  simpa only [Recipe.comparison,cmpFlags] using Recipe.comparison_correct state rn rm

@[simp] theorem add_imm (state : Arm64.State) (rd rn : Fin 31) (value : Addr) :
    exec (.addSub .x64 false false (Recipe.reg rd) (Recipe.reg rn) (.imm value)) state =
      {state.writeX (Recipe.reg rd) (state.x rn+value) with pc := state.pc+4} := by
  simp [execAdd,operand,State.read,State.write,Arm64.Width.bits,State.readX,Lower.add_value,State.writeX,Recipe.reg_toNat,rd.isLt]

@[simp] theorem sub_imm (state : Arm64.State) (rd rn : Fin 31) (value : Addr) :
    exec (.addSub .x64 true false (Recipe.reg rd) (Recipe.reg rn) (.imm value)) state =
      {state.writeX (Recipe.reg rd) (state.x rn-value) with pc := state.pc+4} := by
  simp [execAdd,operand,State.read,State.write,Arm64.Width.bits,State.readX,Lower.sub_value,State.writeX,Recipe.reg_toNat,rd.isLt]

@[simp] theorem select_zero (state : Arm64.State) (rd : Fin 31) (conditionCode : BitVec 4) :
    exec (.select .x64 .csinc (Recipe.reg rd) 31 31 conditionCode) state =
      {state.writeX (Recipe.reg rd) (if condition state.flags conditionCode then 0 else 1) with pc := state.pc+4} := by
  simp [State.read,State.write,Arm64.Width.bits,State.readX]

@[simp] theorem orr_imm (state : Arm64.State) (rd rn : Fin 31) (value : Addr) :
    exec (.logical .x64 .orr false (Recipe.reg rd) (Recipe.reg rn) (.imm value)) state =
      {state.writeX (Recipe.reg rd) (state.x rn ||| value) with pc := state.pc+4} := by
  simp [execLogical,State.read,State.write,Arm64.Width.bits,State.readX,operand,State.writeX,Recipe.reg_toNat,rd.isLt]

@[simp] theorem orr_reg (state : Arm64.State) (rd rn rm : Fin 31) :
    exec (.logical .x64 .orr false (Recipe.reg rd) (Recipe.reg rn) (.shifted (Recipe.reg rm) .lsl 0)) state =
      {state.writeX (Recipe.reg rd) (state.x rn ||| state.x rm) with pc := state.pc+4} := by
  simp [execLogical,State.read,State.write,Arm64.Width.bits,State.readX,operand,shift]

@[simp] theorem move (state : Arm64.State) (rd rn : Fin 31) :
    exec (.logical .x64 .orr false (Recipe.reg rd) 31 (.shifted (Recipe.reg rn) .lsl 0)) state =
      {state.writeX (Recipe.reg rd) (state.x rn) with pc := state.pc+4} :=
  Recipe.move_correct state rd rn

@[simp] theorem constant (state : Arm64.State) (rd : Fin 31) (imm : BitVec 16) :
    exec (.moveWide .x64 .movz (Recipe.reg rd) imm 0) state =
      {state.writeX (Recipe.reg rd) (imm.setWidth 64) with pc := state.pc+4} := by
  simp [execMoveWide,State.write,Arm64.Width.bits]

@[simp] theorem word_ule (a b : Addr) :
    (if decide (b.toNat < a.toNat) then (0 : Addr) else 1) = (if a.ule b then 1 else 0) := by
  simp only [BitVec.ule_eq_decide]
  split <;> simp_all <;> omega

@[simp] theorem word_eq (a b : Addr) :
    (if a != b then (0 : Addr) else 1) = (if a == b then 1 else 0) := by
  by_cases same : a = b <;> simp [same]

@[simp] theorem word_or (a b : Bool) :
    (if a then (1 : Addr) else 0) ||| (if b then 1 else 0) = if a || b then 1 else 0 := by
  cases a <;> cases b <;> rfl

@[simp] theorem branch_false (state : Arm64.State) (offset : Addr) :
    exec (.branch false offset) state = {state with pc := state.pc+offset} := rfl
@[simp] theorem branch_cond (state : Arm64.State) (code : BitVec 4) (offset : Addr) :
    exec (.branchCond code offset) state = {state with pc := if condition state.flags code then state.pc+offset else state.pc+4} := rfl
@[simp] theorem branch_compare (state : Arm64.State) (nonzero : Bool) (r : Reg) (offset : Addr) :
    exec (.compareBranch .x64 nonzero r offset) state =
      {state with pc := if (state.readX r != 0) == nonzero then state.pc+offset else state.pc+4} := rfl

@[simp] theorem beq_nat (a b : Addr) : (a == b) = decide (a.toNat = b.toNat) := by
  apply Bool.eq_iff_iff.mpr
  simp only [beq_iff_eq,decide_eq_true_eq,BitVec.toNat_inj]

@[simp] theorem cmp_imm_r (state : Arm64.State) (rn : Reg) (value : Addr) :
    exec (.addSub .x64 true true 31 rn (.imm value)) state =
      {state with flags := cmpFlags (state.readX rn true) value,pc := state.pc+4} := by
  simp [execAdd,State.read,State.write,Arm64.Width.bits,State.writeX,operand,cmpFlags]

@[simp] theorem cmp_reg_r (state : Arm64.State) (rn rm : Reg) :
    exec (.addSub .x64 true true 31 rn (.shifted rm .lsl 0)) state =
      {state with flags := cmpFlags (state.readX rn) (state.readX rm),pc := state.pc+4} := by
  simp [execAdd,State.read,State.write,Arm64.Width.bits,State.writeX,operand,shift,cmpFlags]

@[simp] theorem sub_imm_r (state : Arm64.State) (rd rn : Reg) (value : Addr) :
    exec (.addSub .x64 true false rd rn (.imm value)) state =
      {state.writeX rd (state.readX rn true-value) true with pc := state.pc+4} := by
  simp [execAdd,operand,State.read,State.write,Arm64.Width.bits,Lower.sub_value]

@[simp] theorem add_imm_r (state : Arm64.State) (rd rn : Reg) (value : Addr) :
    exec (.addSub .x64 false false rd rn (.imm value)) state =
      {state.writeX rd (state.readX rn true+value) true with pc := state.pc+4} := by
  simp [execAdd,operand,State.read,State.write,Arm64.Width.bits,Lower.add_value]

@[simp] theorem select_zero_r (state : Arm64.State) (rd : Reg) (code : BitVec 4) :
    exec (.select .x64 .csinc rd 31 31 code) state =
      {state.writeX rd (if condition state.flags code then 0 else 1) with pc := state.pc+4} := by
  simp [State.read,State.write,Arm64.Width.bits,State.readX]

@[simp] theorem orr_imm_r (state : Arm64.State) (rd rn : Reg) (value : Addr) :
    exec (.logical .x64 .orr false rd rn (.imm value)) state =
      {state.writeX rd (state.readX rn ||| value) true with pc := state.pc+4} := by
  have kind : (Logic.orr != Logic.ands) = true := by decide
  simp [execLogical,State.read,State.write,Arm64.Width.bits,operand,kind]

@[simp] theorem orr_reg_r (state : Arm64.State) (rd rn rm : Reg) :
    exec (.logical .x64 .orr false rd rn (.shifted rm .lsl 0)) state =
      {state.writeX rd (state.readX rn ||| state.readX rm) with pc := state.pc+4} := by
  simp [execLogical,State.read,State.write,Arm64.Width.bits,operand,shift]

@[simp] theorem constant_r (state : Arm64.State) (rd : Reg) (imm : BitVec 16) :
    exec (.moveWide .x64 .movz rd imm 0) state =
      {state.writeX rd (imm.setWidth 64) with pc := state.pc+4} := by
  simp [execMoveWide,State.write,Arm64.Width.bits]

@[simp] theorem cmp_imm_bits (state : Arm64.State) (rn : Reg) (value : Addr) :
    exec (.addSub .x64 true true (31#5) rn (.imm value)) state =
      {state with flags := cmpFlags (state.readX rn true) value,pc := state.pc+4} := cmp_imm_r state rn value
@[simp] theorem cmp_reg_bits (state : Arm64.State) (rn rm : Reg) :
    exec (.addSub .x64 true true (31#5) rn (.shifted rm .lsl 0)) state =
      {state with flags := cmpFlags (state.readX rn) (state.readX rm),pc := state.pc+4} := cmp_reg_r state rn rm
@[simp] theorem select_zero_bits (state : Arm64.State) (rd : Reg) (code : BitVec 4) :
    exec (.select .x64 .csinc rd (31#5) (31#5) code) state =
      {state.writeX rd (if condition state.flags code then 0 else 1) with pc := state.pc+4} := select_zero_r state rd code
@[simp] theorem cond0_bits (a b : Addr) : condition (cmpFlags a b) (0#4) = (a == b) := cond0 a b
@[simp] theorem cond1_bits (a b : Addr) : condition (cmpFlags a b) (1#4) = (a != b) := cond1 a b
@[simp] theorem cond2_bits (a b : Addr) : condition (cmpFlags a b) (2#4) = decide (b.toNat ≤ a.toNat) := cond2 a b
@[simp] theorem cond3_bits (a b : Addr) : condition (cmpFlags a b) (3#4) = decide (a.toNat < b.toNat) := cond3 a b
@[simp] theorem cond8_bits (a b : Addr) : condition (cmpFlags a b) (8#4) = decide (b.toNat < a.toNat) := cond8 a b
@[simp] theorem cond9_bits (a b : Addr) : condition (cmpFlags a b) (9#4) = decide (a.toNat ≤ b.toNat) := cond9 a b

end SShape.Split.Values.Asm
