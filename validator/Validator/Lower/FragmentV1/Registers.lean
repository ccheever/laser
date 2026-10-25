import Validator.Lower.FragmentV1.Execution
import Validator.Lower.ScalarBridge
import Validator.Lower.ExecRules

/-!
[inferred] Recipes use the full x0–x30 register space, including allocated
x24–x28; S1's fixed x24 scratch convention therefore cannot be reused here.
-- @ref LLP 0002.003#34-producers — scalar instruction recipes independent of an encoder implementation.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Recipe
set_option backward.isDefEq.respectTransparency false

@[simp] theorem logic_beq (a b : Arm64.Logic) : (a == b) = decide (a = b) := by
  cases a <;> cases b <;> rfl

@[simp] theorem shift_zero (a : Addr) : a <<< 0 = a := BitVec.shiftLeft_zero a

def reg (r : Fin 31) : Arm64.Reg := BitVec.ofNat 5 r.val

@[simp] theorem reg_toNat (r : Fin 31) : (reg r).toNat = r.val := by
  simp [reg, Nat.mod_eq_of_lt (show r.val < 32 by omega)]

@[simp] theorem read_reg (s : Arm64.State) (r : Fin 31) (sp : Bool) :
    s.readX (reg r) sp = s.x r := by simp [Arm64.State.readX, r.isLt]

@[simp] theorem write_reg_same (s : Arm64.State) (r : Fin 31) (v : Addr) :
    (s.writeX (reg r) v).x r = v := by simp [Arm64.State.writeX, r.isLt]

@[simp] theorem write_reg_other (s : Arm64.State) (r q : Fin 31) (v : Addr) (h : q ≠ r) :
    (s.writeX (reg r) v).x q = s.x q := by
  have hn : q.val ≠ r.val := fun he => h (Fin.ext he)
  simp [Arm64.State.writeX, r.isLt, hn]

@[simp] theorem read_reg_pc (s : Arm64.State) (pc : Addr) (r : Fin 31) :
    ({s with pc := pc} : Arm64.State).x r = s.x r := rfl

@[simp] theorem write_reg_twice (s : Arm64.State) (r : Fin 31) (v w : Addr) :
    (s.writeX (reg r) v).writeX (reg r) w = s.writeX (reg r) w := by
  simp only [Arm64.State.writeX, reg_toNat, r.isLt, ↓reduceDIte]
  congr 1
  funext q
  split <;> rfl

def move (dst src : Fin 31) : Arm64.Instr :=
  .logical .x64 .orr false (reg dst) 31 (.shifted (reg src) .lsl 0)

theorem move_correct (s : Arm64.State) (dst src : Fin 31) :
    Arm64.exec (move dst src) s = {s.writeX (reg dst) (s.x src) with pc := s.pc+4} := by
  simp [move, Arm64.execLogical, Arm64.operand, Arm64.shift,
    Arm64.State.read, Arm64.State.write, Arm64.Width.bits, Arm64.State.readX, BitVec.zero_or]

def constant (dst : Fin 31) (v : Addr) : List Arm64.Instr :=
  [.moveWide .x64 .movz (reg dst) (v.extractLsb' 0 16) 0,
   .moveWide .x64 .movk (reg dst) (v.extractLsb' 16 16) 16,
   .moveWide .x64 .movk (reg dst) (v.extractLsb' 32 16) 32,
   .moveWide .x64 .movk (reg dst) (v.extractLsb' 48 16) 48]

private theorem keep16_bits : ∀ i : Fin 64,
    (18446744069414649855#64).getLsbD i = !(decide (16 ≤ i.val ∧ i.val < 32)) := by decide

private theorem keep32_bits : ∀ i : Fin 64,
    (18446462603027808255#64).getLsbD i = !(decide (32 ≤ i.val ∧ i.val < 48)) := by decide

private theorem keep48_bits : ∀ i : Fin 64,
    (281474976710655#64).getLsbD i = decide (i.val < 48) := by decide

theorem constant_value (s : Arm64.State) (dst : Fin 31) (v : Addr) :
    (Lower.execList (constant dst v) s).x dst = v := by
  simp [constant, Lower.execList_cons, Lower.execList_nil,
    Arm64.execMoveWide, Arm64.State.read, Arm64.State.write, Arm64.Width.bits]
  apply BitVec.eq_of_getLsbD_eq
  intro i hi
  simp [BitVec.getLsbD_or, BitVec.getLsbD_and,
    BitVec.getLsbD_shiftLeft, BitVec.getLsbD_extractLsb', BitVec.getLsbD_setWidth]
  rw [keep16_bits ⟨i, hi⟩, keep32_bits ⟨i, hi⟩, keep48_bits ⟨i, hi⟩]
  obtain h | h | h | h : i < 16 ∨ (16 ≤ i ∧ i < 32) ∨
      (32 ≤ i ∧ i < 48) ∨ (48 ≤ i ∧ i < 64) := by omega
  · simp [hi, h, show i < 32 by omega, show i < 48 by omega,
      show ¬16 ≤ i by omega, show ¬32 ≤ i by omega]
  · simp [hi, h.1, h.2, show ¬i < 16 by omega, show i < 48 by omega,
      show ¬32 ≤ i by omega, show i-16 < 16 by omega,
      show i-16 < 64 by omega, show 16+(i-16) = i by omega]
  · simp [hi, h.1, h.2, show ¬i < 16 by omega, show ¬i < 32 by omega,
      show i-32 < 16 by omega, show i-32 < 64 by omega,
      show 32+(i-32) = i by omega]
  · simp [hi, h.1, show ¬i < 16 by omega, show ¬i < 32 by omega,
      show ¬i < 48 by omega, show i-48 < 16 by omega,
      show i-48 < 64 by omega, show 48+(i-48) = i by omega]

theorem constant_other (s : Arm64.State) (dst q : Fin 31) (v : Addr) (h : q ≠ dst) :
    (Lower.execList (constant dst v) s).x q = s.x q := by
  simp [constant, Arm64.execMoveWide, Arm64.State.write,
    Arm64.Width.bits, write_reg_other, h]

theorem constant_mem (s : Arm64.State) (dst : Fin 31) (v : Addr) :
    (Lower.execList (constant dst v) s).mem = s.mem := by
  simp [constant, Arm64.execMoveWide, Arm64.State.write,
    Arm64.Width.bits, Arm64.State.writeX, dst.isLt]

theorem constant_pc (s : Arm64.State) (dst : Fin 31) (v : Addr) :
    (Lower.execList (constant dst v) s).pc = s.pc+16 := by
  simp [constant, Arm64.execMoveWide, Arm64.State.write,
    Arm64.Width.bits, BitVec.add_assoc]

def add (dst lhs rhs : Fin 31) : Arm64.Instr :=
  .addSub .x64 false false (reg dst) (reg lhs) (.shifted (reg rhs) .lsl 0)

theorem add_correct (s : Arm64.State) (dst lhs rhs : Fin 31) :
    Arm64.exec (add dst lhs rhs) s =
      {s.writeX (reg dst) (s.x lhs+s.x rhs) with pc := s.pc+4} := by
  simp [add, Arm64.execAdd, Arm64.operand, Arm64.shift,
    Arm64.State.read, Arm64.State.write, Arm64.Width.bits, Lower.add_value]

def sub (dst lhs rhs : Fin 31) : Arm64.Instr :=
  .addSub .x64 true false (reg dst) (reg lhs) (.shifted (reg rhs) .lsl 0)

theorem sub_correct (s : Arm64.State) (dst lhs rhs : Fin 31) :
    Arm64.exec (sub dst lhs rhs) s =
      {s.writeX (reg dst) (s.x lhs-s.x rhs) with pc := s.pc+4} := by
  simp [sub, Arm64.execAdd, Arm64.operand, Arm64.shift,
    Arm64.State.read, Arm64.State.write, Arm64.Width.bits, Lower.sub_value]

@[simp] theorem exec_multiply (s : Arm64.State) (w : Arm64.Width) (sub : Bool)
    (d a b c : Arm64.Reg) :
    Arm64.exec (.multiply w sub d a b c) s =
      {s.write w d (if sub then s.read w c - s.read w a * s.read w b
        else s.read w c + s.read w a * s.read w b) with pc := s.pc+4} := rfl

def mul (dst lhs rhs : Fin 31) : Arm64.Instr :=
  .multiply .x64 false (reg dst) (reg lhs) (reg rhs) 31

theorem mul_correct (s : Arm64.State) (dst lhs rhs : Fin 31) :
    Arm64.exec (mul dst lhs rhs) s =
      {s.writeX (reg dst) (s.x lhs*s.x rhs) with pc := s.pc+4} := by
  simp [mul, Arm64.State.read, Arm64.State.write, Arm64.Width.bits,
    Arm64.State.readX, BitVec.zero_add]

def logical (op : Arm64.Logic) (dst lhs rhs : Fin 31) : Arm64.Instr :=
  .logical .x64 op false (reg dst) (reg lhs) (.shifted (reg rhs) .lsl 0)

theorem logical_correct (s : Arm64.State) (op : Arm64.Logic) (dst lhs rhs : Fin 31)
    (h : op ≠ .ands) :
    Arm64.exec (logical op dst lhs rhs) s =
      {s.writeX (reg dst) (match op with
        | .and | .ands => s.x lhs &&& s.x rhs
        | .orr => s.x lhs ||| s.x rhs
        | .eor => s.x lhs ^^^ s.x rhs) with pc := s.pc+4} := by
  cases op
  case ands => exact False.elim (h rfl)
  all_goals simp [logical, Arm64.execLogical,
    Arm64.operand, Arm64.shift, Arm64.State.read, Arm64.State.write, Arm64.Width.bits]

def boolNot (dst src : Fin 31) : Arm64.Instr :=
  .logical .x64 .eor false (reg dst) (reg src) (.imm 1)

theorem boolNot_correct (s : Arm64.State) (dst src : Fin 31) (b : Bool)
    (h : s.x src = if b then 1 else 0) :
    (Arm64.exec (boolNot dst src) s).x dst = if !b then 1 else 0 := by
  cases b <;> simp [boolNot, Arm64.execLogical, Arm64.operand,
    Arm64.State.read, Arm64.State.write, Arm64.Width.bits, h, Arm64.State.writeX, dst.isLt]

/-- Width normalization at the expression boundary, before canonical home stores. -/
def normalize (width : Width) (dst src : Fin 31) : Arm64.Instr :=
  match width with
  | .w8 => .bitfield .x64 false (reg dst) (reg src) 0 7
  | .w16 => .bitfield .x64 false (reg dst) (reg src) 0 15
  | .w32 => .logical .w32 .orr false (reg dst) 31 (.shifted (reg src) .lsl 0)
  | .w64 => move dst src

theorem low8_masks : Arm64.decodeBitMasks .x64 true 7 0 false = some (255, 255) := by decide

theorem low16_masks : Arm64.decodeBitMasks .x64 true 15 0 false = some (65535, 65535) := by decide

private theorem low8_bits : ∀ i : Fin 64,
    (255#64).getLsbD i = decide (i.val < 8) := by decide

private theorem low16_bits : ∀ i : Fin 64,
    (65535#64).getLsbD i = decide (i.val < 16) := by decide

theorem normalize_correct (s : Arm64.State) (width : Width) (dst src : Fin 31) :
    (Arm64.exec (normalize width dst src) s).x dst =
      ((s.x src).setWidth width.bits).setWidth 64 := by
  cases width <;> simp [normalize, move_correct, Arm64.execBitfield,
    show (Arm64.Width.x64 == Arm64.Width.x64) = true by decide,
    low8_masks, low16_masks, Arm64.execLogical, Arm64.operand, Arm64.shift,
    Arm64.State.read, Arm64.State.write, Arm64.Width.bits, Width.bits, BitVec.zero_or]
  all_goals
    apply BitVec.eq_of_getLsbD_eq
    intro i hi
    simp [BitVec.getLsbD_and, BitVec.getLsbD_setWidth]
    first | rw [low8_bits ⟨i, hi⟩] | rw [low16_bits ⟨i, hi⟩]
    simp [hi, Bool.and_comm]

#print axioms constant_value
#print axioms add_correct
#print axioms normalize_correct
end Recipe
end Validator.Lower.FragmentV1
