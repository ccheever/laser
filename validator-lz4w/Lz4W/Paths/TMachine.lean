import Lz4W.Paths.TTransfer
import Validator.Lower.Conditions
import Validator.Lower.Utf8LayerInstr

/-! [inferred] Word-local control helpers. These may be hoisted after the lanes join.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — actual guarded steps and exact tails.
-/
namespace Lz4W.Paths.T
open Validator Arm64 Machine Split
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

abbrev add64 (rd rn rm : Reg) : Instr := .addSub .x64 false false rd rn (.shifted rm .lsl 0)
abbrev sub64 (rd rn rm : Reg) : Instr := .addSub .x64 true false rd rn (.shifted rm .lsl 0)
abbrev cmp64 (rn rm : Reg) : Instr := .addSub .x64 true true 31 rn (.shifted rm .lsl 0)
abbrev cmpImm64 (rn : Reg) (v : Addr) : Instr := .addSub .x64 true true 31 rn (.imm v)
abbrev cmpImm32 (rn : Reg) (v : Addr) : Instr := .addSub .w32 true true 31 rn (.imm v)
abbrev mov64 (rd rn : Reg) : Instr := .logical .x64 .orr false rd 31 (.shifted rn .lsl 0)

def ops : Nat → Instr
  | 136 => sub64 12 3 2
  | 137 => cmp64 7 12
  | 138 => .branchCond 8 384
  | 139 => add64 10 2 7
  | 140 => sub64 12 12 7
  | 141 => cmpImm64 12 32
  | 142 => .branchCond 3 252
  | 152 => sub64 12 3 10
  | 153 => cmpImm64 12 16
  | 154 => .branchCond 3 204
  | 205 => cmpImm32 8 16
  | 206 => .branchCond 3 36
  | 207 => sub64 7 10 2
  | 208 => cmpImm64 7 16
  | 209 => .branchCond 3 24
  | 210 => .memory true .q 0 9 (.post 16)
  | 211 => .memory false .q 0 2 (.post 16)
  | 212 => sub64 7 10 2
  | 213 => cmpImm64 7 16
  | 214 => .branchCond 2 (BitVec.ofInt 64 (-16))
  | 215 => cmpImm32 8 8
  | 216 => .branchCond 3 36
  | 217 => sub64 7 10 2
  | 218 => cmpImm64 7 8
  | 219 => .branchCond 3 24
  | 220 => .memory true .x 12 9 (.post 8)
  | 221 => .memory false .x 12 2 (.post 8)
  | 222 => sub64 7 10 2
  | 223 => cmpImm64 7 8
  | 224 => .branchCond 2 (BitVec.ofInt 64 (-16))
  | 225 => cmp64 2 10
  | 226 => .branchCond 2 20
  | 227 => .memory true .b 12 9 (.post 1)
  | 228 => .memory false .b 12 2 (.post 1)
  | 229 => cmp64 2 10
  | 230 => .branchCond 3 (BitVec.ofInt 64 (-12))
  | 231 => mov64 2 10
  | 232 => cmp64 0 1
  | 233 => .branchCond 3 (BitVec.ofInt 64 (-856))
  | _ => .branch false 0

theorem ops_word : ∀ j ∈ [136,137,138,139,140,141,142,152,153,154,205,206,207,208,209,
    210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230,
    231,232,233], Image.instructions[j]? = some (ops j) := by decide

@[simp] theorem exec_add64 (s : State) (rd rn rm : Reg) :
    exec (.addSub .x64 false false rd rn (.shifted rm .lsl 0)) s = {s.writeX rd (s.readX rn + s.readX rm) with pc := s.pc+4} := by
  simp [add64, Lower.exec_add, execAdd, State.read, State.write, Width.bits,
    operand, shift, BitVec.shiftLeft_zero, Lower.add_value]
  try rfl

@[simp] theorem exec_sub64 (s : State) (rd rn rm : Reg) :
    exec (.addSub .x64 true false rd rn (.shifted rm .lsl 0)) s = {s.writeX rd (s.readX rn - s.readX rm) with pc := s.pc+4} := by
  simp [sub64, Lower.exec_add, execAdd, State.read, State.write, Width.bits,
    operand, shift, BitVec.shiftLeft_zero, Lower.sub_value]
  try rfl

@[simp] theorem exec_cmp64 (s : State) (rn rm : Reg) :
    exec (.addSub .x64 true true 31 rn (.shifted rm .lsl 0)) s =
      {s with flags := (addWithCarry (s.readX rn) (~~~s.readX rm) true).2, pc := s.pc+4} := by
  simp [cmp64, Lower.exec_add, execAdd, State.read, State.write, Width.bits,
    operand, shift, BitVec.shiftLeft_zero, State.writeX]
  try rfl

@[simp] theorem exec_cmpImm64 (s : State) (rn : Reg) (v : Addr) :
    exec (.addSub .x64 true true 31 rn (.imm v)) s =
      {s with flags := (addWithCarry (s.readX rn true) (~~~v) true).2, pc := s.pc+4} := by
  simp [cmpImm64, Lower.exec_add, execAdd, State.read, State.write, Width.bits,
    operand, State.writeX]
  try rfl

@[simp] theorem exec_cmpImm32 (s : State) (rn : Reg) (v : Addr) :
    exec (.addSub .w32 true true 31 rn (.imm v)) s =
      {s with flags := (addWithCarry ((s.readX rn true).setWidth 32)
        (~~~(v.setWidth 32)) true).2, pc := s.pc+4} := by
  simp [cmpImm32, Lower.exec_add, execAdd, State.read, State.write, Width.bits,
    operand, State.writeX]
  try rfl

@[simp] theorem exec_mov64 (s : State) (rd rn : Reg) :
    exec (.logical .x64 .orr false rd 31 (.shifted rn .lsl 0)) s = {s.writeX rd (s.readX rn) with pc := s.pc+4} := by
  simp [mov64, Lower.exec_logical, execLogical, State.read, State.write, Width.bits,
    operand, shift, BitVec.shiftLeft_zero, State.readX]
  try rfl

@[simp↓] theorem condition_lo (a b : Addr) :
    condition (addWithCarry a (~~~b) true).2 (3#4) = decide (a < b) :=
  Lower.condition_sub .lo a b
@[simp↓] theorem condition_hs (a b : Addr) :
    condition (addWithCarry a (~~~b) true).2 (2#4) = decide (b ≤ a) := by
  simp [condition, Lower.sub_carry]
@[simp↓] theorem condition_hi (a b : Addr) :
    condition (addWithCarry a (~~~b) true).2 (8#4) = decide (b < a) := by
  simp [condition, Lower.sub_carry, Lower.sub_zero, BitVec.le_def, BitVec.lt_def]
  apply Bool.eq_iff_iff.mpr
  simp only [Bool.and_eq_true, decide_eq_true_eq, Bool.not_eq_true', beq_eq_false_iff_ne, ← BitVec.toNat_inj]
  constructor
  · rintro ⟨hle, hne⟩
    have hne' : a.toNat ≠ b.toNat := fun he => hne (BitVec.eq_of_toNat_eq he)
    omega
  · intro h
    refine ⟨by omega, ?_⟩
    intro e
    subst b
    omega

@[simp↓] theorem condition_lo32 (a b : BitVec 32) :
    condition (addWithCarry a (~~~b) true).2 (3#4) = decide (a < b) :=
  Lower.Utf8Layer.condition_sub32 .lo a b

@[simp] theorem condition_rhs_hs (a b : Addr) :
    condition (addWithCarry a b true).2 (2#4) = decide ((~~~b) ≤ a) := by
  have h := condition_hs a (~~~b)
  simpa only [BitVec.not_not] using h
@[simp] theorem condition_rhs_lo (a b : Addr) :
    condition (addWithCarry a b true).2 (3#4) = decide (a < (~~~b)) := by
  have h := condition_lo a (~~~b)
  simpa only [BitVec.not_not] using h
@[simp] theorem condition_rhs_hi (a b : Addr) :
    condition (addWithCarry a b true).2 (8#4) = decide ((~~~b) < a) := by
  have h := condition_hi a (~~~b)
  simpa only [BitVec.not_not] using h
@[simp] theorem condition_rhs_lo32 (a b : BitVec 32) :
    condition (addWithCarry a b true).2 (3#4) = decide (a < (~~~b)) := by
  have h := condition_lo32 a (~~~b)
  simpa only [BitVec.not_not] using h

-- [inferred] Finite paths record the actual PC and access guard at every word.
def execs : List Nat → State → State
  | [], s => s
  | j::js, s => execs js (exec (ops j) s)

def Chain (c : Context) : List Nat → State → Prop
  | [], _ => True
  | j::js, s => Image.instructions[j]? = some (ops j) ∧ s.pc = pc c j ∧
      AccessSafe c.args (ops j) s ∧ Chain c js (exec (ops j) s)

theorem chain_segment (c : Context) (js : List Nat) (s : State)
    (hp : Placed c.base s.mem) (h : Chain c js s) :
    Segment c s (execs js s) js.length := by
  induction js generalizing s with
  | nil => exact segment_refl c s
  | cons j js ih =>
    obtain ⟨hi, hpc, ha, hrest⟩ := h
    have first := segment_step_at c s hp j (ops j) hi hpc ha
    have hp' := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint hp first.frame
    simpa only [execs, List.length_cons, Nat.add_comm] using
      segment_trans c s _ _ 1 js.length first (ih _ hp' hrest)

theorem ptr_sub (base : Addr) {i j : Nat} (h : j ≤ i) :
    ptr base i - ptr base j = BitVec.ofNat 64 (i-j) := by
  have eq : i = j+(i-j) := by omega
  conv => lhs; rw [eq]
  rw [ptr, ptr, BitVec.ofNat_add]
  rw [← BitVec.add_assoc]
  rw [BitVec.add_comm]
  exact BitVec.add_sub_cancel _ _

@[simp] theorem exec_bc (s : State) (cond : BitVec 4) (off : Addr) :
    exec (.branchCond cond off) s =
      {s with pc := if condition s.flags cond then s.pc+off else s.pc+4} := rfl

@[simp] theorem word136 : Image.instructions[136]? = some (ops 136) := ops_word 136 (by decide)
@[simp] theorem access136 (a : Args) (s : State) : AccessSafe a (ops 136) s := access_none rfl
@[simp] theorem word137 : Image.instructions[137]? = some (ops 137) := ops_word 137 (by decide)
@[simp] theorem access137 (a : Args) (s : State) : AccessSafe a (ops 137) s := access_none rfl
@[simp] theorem word138 : Image.instructions[138]? = some (ops 138) := ops_word 138 (by decide)
@[simp] theorem access138 (a : Args) (s : State) : AccessSafe a (ops 138) s := access_none rfl
@[simp] theorem word139 : Image.instructions[139]? = some (ops 139) := ops_word 139 (by decide)
@[simp] theorem access139 (a : Args) (s : State) : AccessSafe a (ops 139) s := access_none rfl
@[simp] theorem word140 : Image.instructions[140]? = some (ops 140) := ops_word 140 (by decide)
@[simp] theorem access140 (a : Args) (s : State) : AccessSafe a (ops 140) s := access_none rfl
@[simp] theorem word141 : Image.instructions[141]? = some (ops 141) := ops_word 141 (by decide)
@[simp] theorem access141 (a : Args) (s : State) : AccessSafe a (ops 141) s := access_none rfl
@[simp] theorem word142 : Image.instructions[142]? = some (ops 142) := ops_word 142 (by decide)
@[simp] theorem access142 (a : Args) (s : State) : AccessSafe a (ops 142) s := access_none rfl
@[simp] theorem word152 : Image.instructions[152]? = some (ops 152) := ops_word 152 (by decide)
@[simp] theorem access152 (a : Args) (s : State) : AccessSafe a (ops 152) s := access_none rfl
@[simp] theorem word153 : Image.instructions[153]? = some (ops 153) := ops_word 153 (by decide)
@[simp] theorem access153 (a : Args) (s : State) : AccessSafe a (ops 153) s := access_none rfl
@[simp] theorem word154 : Image.instructions[154]? = some (ops 154) := ops_word 154 (by decide)
@[simp] theorem access154 (a : Args) (s : State) : AccessSafe a (ops 154) s := access_none rfl
@[simp] theorem word205 : Image.instructions[205]? = some (ops 205) := ops_word 205 (by decide)
@[simp] theorem access205 (a : Args) (s : State) : AccessSafe a (ops 205) s := access_none rfl
@[simp] theorem word206 : Image.instructions[206]? = some (ops 206) := ops_word 206 (by decide)
@[simp] theorem access206 (a : Args) (s : State) : AccessSafe a (ops 206) s := access_none rfl
@[simp] theorem word207 : Image.instructions[207]? = some (ops 207) := ops_word 207 (by decide)
@[simp] theorem access207 (a : Args) (s : State) : AccessSafe a (ops 207) s := access_none rfl
@[simp] theorem word208 : Image.instructions[208]? = some (ops 208) := ops_word 208 (by decide)
@[simp] theorem access208 (a : Args) (s : State) : AccessSafe a (ops 208) s := access_none rfl
@[simp] theorem word209 : Image.instructions[209]? = some (ops 209) := ops_word 209 (by decide)
@[simp] theorem access209 (a : Args) (s : State) : AccessSafe a (ops 209) s := access_none rfl
@[simp] theorem word210 : Image.instructions[210]? = some (ops 210) := ops_word 210 (by decide)
@[simp] theorem word211 : Image.instructions[211]? = some (ops 211) := ops_word 211 (by decide)
@[simp] theorem word212 : Image.instructions[212]? = some (ops 212) := ops_word 212 (by decide)
@[simp] theorem access212 (a : Args) (s : State) : AccessSafe a (ops 212) s := access_none rfl
@[simp] theorem word213 : Image.instructions[213]? = some (ops 213) := ops_word 213 (by decide)
@[simp] theorem access213 (a : Args) (s : State) : AccessSafe a (ops 213) s := access_none rfl
@[simp] theorem word214 : Image.instructions[214]? = some (ops 214) := ops_word 214 (by decide)
@[simp] theorem access214 (a : Args) (s : State) : AccessSafe a (ops 214) s := access_none rfl
@[simp] theorem word215 : Image.instructions[215]? = some (ops 215) := ops_word 215 (by decide)
@[simp] theorem access215 (a : Args) (s : State) : AccessSafe a (ops 215) s := access_none rfl
@[simp] theorem word216 : Image.instructions[216]? = some (ops 216) := ops_word 216 (by decide)
@[simp] theorem access216 (a : Args) (s : State) : AccessSafe a (ops 216) s := access_none rfl
@[simp] theorem word217 : Image.instructions[217]? = some (ops 217) := ops_word 217 (by decide)
@[simp] theorem access217 (a : Args) (s : State) : AccessSafe a (ops 217) s := access_none rfl
@[simp] theorem word218 : Image.instructions[218]? = some (ops 218) := ops_word 218 (by decide)
@[simp] theorem access218 (a : Args) (s : State) : AccessSafe a (ops 218) s := access_none rfl
@[simp] theorem word219 : Image.instructions[219]? = some (ops 219) := ops_word 219 (by decide)
@[simp] theorem access219 (a : Args) (s : State) : AccessSafe a (ops 219) s := access_none rfl
@[simp] theorem word220 : Image.instructions[220]? = some (ops 220) := ops_word 220 (by decide)
@[simp] theorem word221 : Image.instructions[221]? = some (ops 221) := ops_word 221 (by decide)
@[simp] theorem word222 : Image.instructions[222]? = some (ops 222) := ops_word 222 (by decide)
@[simp] theorem access222 (a : Args) (s : State) : AccessSafe a (ops 222) s := access_none rfl
@[simp] theorem word223 : Image.instructions[223]? = some (ops 223) := ops_word 223 (by decide)
@[simp] theorem access223 (a : Args) (s : State) : AccessSafe a (ops 223) s := access_none rfl
@[simp] theorem word224 : Image.instructions[224]? = some (ops 224) := ops_word 224 (by decide)
@[simp] theorem access224 (a : Args) (s : State) : AccessSafe a (ops 224) s := access_none rfl
@[simp] theorem word225 : Image.instructions[225]? = some (ops 225) := ops_word 225 (by decide)
@[simp] theorem access225 (a : Args) (s : State) : AccessSafe a (ops 225) s := access_none rfl
@[simp] theorem word226 : Image.instructions[226]? = some (ops 226) := ops_word 226 (by decide)
@[simp] theorem access226 (a : Args) (s : State) : AccessSafe a (ops 226) s := access_none rfl
@[simp] theorem word227 : Image.instructions[227]? = some (ops 227) := ops_word 227 (by decide)
@[simp] theorem word228 : Image.instructions[228]? = some (ops 228) := ops_word 228 (by decide)
@[simp] theorem word229 : Image.instructions[229]? = some (ops 229) := ops_word 229 (by decide)
@[simp] theorem access229 (a : Args) (s : State) : AccessSafe a (ops 229) s := access_none rfl
@[simp] theorem word230 : Image.instructions[230]? = some (ops 230) := ops_word 230 (by decide)
@[simp] theorem access230 (a : Args) (s : State) : AccessSafe a (ops 230) s := access_none rfl
@[simp] theorem word231 : Image.instructions[231]? = some (ops 231) := ops_word 231 (by decide)
@[simp] theorem access231 (a : Args) (s : State) : AccessSafe a (ops 231) s := access_none rfl
@[simp] theorem word232 : Image.instructions[232]? = some (ops 232) := ops_word 232 (by decide)
@[simp] theorem access232 (a : Args) (s : State) : AccessSafe a (ops 232) s := access_none rfl
@[simp] theorem word233 : Image.instructions[233]? = some (ops 233) := ops_word 233 (by decide)
@[simp] theorem access233 (a : Args) (s : State) : AccessSafe a (ops 233) s := access_none rfl

#print axioms ops_word
#print axioms chain_segment
end Lz4W.Paths.T
