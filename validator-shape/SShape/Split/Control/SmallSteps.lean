import SShape.Split.Control.Arithmetic
import STune.Split.Control.Predicates

/-! [inferred] Small scalar rules expose ordinary unsigned comparisons and
Boolean materialization while preserving the actual Arm64 semantics.
-- @ref LLP 0002.003#34-producers — normalize actual macro instructions before applying the arithmetic identity.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def cmpFlags (a b : Addr) : Arm64.Flags := (Arm64.addWithCarry a (~~~b) true).2

@[simp] theorem cmpFlags_eq (a b : Addr) : Arm64.condition (cmpFlags a b) (BitVec.ofNat 4 0) = (a == b) := by
  simpa only [Lower.condCode,cmpFlags,BitVec.ofNat_eq_ofNat] using Lower.condition_sub .eq a b
@[simp] theorem cmpFlags_lo (a b : Addr) : Arm64.condition (cmpFlags a b) (BitVec.ofNat 4 3) = decide (a < b) := by
  simpa only [Lower.condCode,cmpFlags,BitVec.ofNat_eq_ofNat] using Lower.condition_sub .lo a b
@[simp] theorem cmpFlags_ls (a b : Addr) : Arm64.condition (cmpFlags a b) (BitVec.ofNat 4 9) = decide (a ≤ b) := by
  simpa only [Lower.condCode,cmpFlags,BitVec.ofNat_eq_ofNat] using Lower.condition_sub .ls a b
@[simp] theorem cmpFlags_hs (a b : Addr) : Arm64.condition (cmpFlags a b) (BitVec.ofNat 4 2) = decide (b ≤ a) := by
  simp [cmpFlags,Arm64.condition,Lower.sub_carry]
@[simp] theorem cmpFlags_hi (a b : Addr) : Arm64.condition (cmpFlags a b) (BitVec.ofNat 4 8) = decide (b < a) := by
  simpa [cmpFlags,BitVec.lt_def] using Recipe.comparison_condition .gt .unsigned a b (by simp)

 theorem exec_cset (state : Arm64.State) (rd : Reg) (condition : BitVec 4) (bound : condition.toNat < 14) :
    Arm64.exec (.select .x64 .csinc rd 31 31 (condition ^^^ 1)) state =
      {state.writeX rd (if Arm64.condition state.flags condition then 1 else 0) with pc := state.pc+4} := by
  change {state.write .x64 rd (if Arm64.condition state.flags (condition ^^^ 1) then 0 else 0+1) with pc := state.pc+4} = _
  rw [STune.Split.Control.inverse_condition state.flags condition bound]
  cases tested : Arm64.condition state.flags condition <;> simp [Arm64.State.write,Arm64.Width.bits]

 theorem exec_cmp_imm (state : Arm64.State) (rn : Fin 31) (value : Addr) :
    Arm64.exec (.addSub .x64 true true 31 (Recipe.reg rn) (.imm value)) state =
      {state with flags := cmpFlags (state.x rn) value,pc := state.pc+4} := by
  simp [Arm64.execAdd,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,
    Arm64.operand,Recipe.read_reg,Arm64.State.writeX,cmpFlags]

 theorem exec_cmp_reg (state : Arm64.State) (rn rm : Fin 31) :
    Arm64.exec (.addSub .x64 true true 31 (Recipe.reg rn) (.shifted (Recipe.reg rm) .lsl 0)) state =
      {state with flags := cmpFlags (state.x rn) (state.x rm),pc := state.pc+4} :=
  Recipe.comparison_correct state rn rm

@[simp] theorem exec_cmpI (state : Arm64.State) (rn : Reg) (value : Addr) :
    Arm64.exec (.addSub .x64 true true (BitVec.ofNat 5 31) rn (.imm value)) state =
      {state with flags := cmpFlags (state.readX rn true) value,pc := state.pc+4} := by
  simp [Arm64.execAdd,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.operand,
    Arm64.State.writeX,cmpFlags]

@[simp] theorem exec_cmpR (state : Arm64.State) (rn rm : Reg) :
    Arm64.exec (.addSub .x64 true true (BitVec.ofNat 5 31) rn (.shifted rm .lsl 0)) state =
      {state with flags := cmpFlags (state.readX rn) (state.readX rm),pc := state.pc+4} := by
  simp [Arm64.execAdd,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.operand,
    Arm64.shift,Arm64.State.writeX,cmpFlags]

@[simp] theorem exec_cset_hs (state : Arm64.State) (rd : Reg) :
    Arm64.exec (.select .x64 .csinc rd (BitVec.ofNat 5 31) (BitVec.ofNat 5 31) (BitVec.ofNat 4 3)) state =
      {state.writeX rd (if Arm64.condition state.flags 2 then 1 else 0) with pc := state.pc+4} := by
  have result := exec_cset state rd 2 (by decide)
  change Arm64.exec (.select .x64 .csinc rd (BitVec.ofNat 5 31) (BitVec.ofNat 5 31) (BitVec.ofNat 4 3)) state = _ at result
  exact result
@[simp] theorem exec_cset_ls (state : Arm64.State) (rd : Reg) :
    Arm64.exec (.select .x64 .csinc rd (BitVec.ofNat 5 31) (BitVec.ofNat 5 31) (BitVec.ofNat 4 8)) state =
      {state.writeX rd (if Arm64.condition state.flags 9 then 1 else 0) with pc := state.pc+4} := by
  have result := exec_cset state rd 9 (by decide)
  change Arm64.exec (.select .x64 .csinc rd (BitVec.ofNat 5 31) (BitVec.ofNat 5 31) (BitVec.ofNat 4 8)) state = _ at result
  exact result
@[simp] theorem exec_cset_eq (state : Arm64.State) (rd : Reg) :
    Arm64.exec (.select .x64 .csinc rd (BitVec.ofNat 5 31) (BitVec.ofNat 5 31) (BitVec.ofNat 4 1)) state =
      {state.writeX rd (if Arm64.condition state.flags 0 then 1 else 0) with pc := state.pc+4} := by
  have result := exec_cset state rd 0 (by decide)
  change Arm64.exec (.select .x64 .csinc rd (BitVec.ofNat 5 31) (BitVec.ofNat 5 31) (BitVec.ofNat 4 1)) state = _ at result
  exact result

@[simp] theorem exec_cb (state : Arm64.State) (width : Arm64.Width) (nonzero : Bool) (rt : Reg) (off : Addr) :
    Arm64.exec (.compareBranch width nonzero rt off) state =
      {state with pc := if (state.read width rt != 0) == nonzero then state.pc+off else state.pc+4} := rfl

@[simp] theorem exec_movZ (state : Arm64.State) (rd : Reg) (value : BitVec 16) :
    Arm64.exec (.moveWide .x64 .movz rd value 0) state =
      {state.writeX rd (value.setWidth 64) with pc := state.pc+4} := by
  simp [Arm64.execMoveWide,Arm64.State.write,Arm64.Width.bits]

@[simp] theorem exec_movR (state : Arm64.State) (rd rn : Reg) :
    Arm64.exec (.logical .x64 .orr false rd (BitVec.ofNat 5 31) (.shifted rn .lsl 0)) state =
      {state.writeX rd (state.readX rn) with pc := state.pc+4} := by
  simp [Arm64.execLogical,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.operand,Arm64.shift,Arm64.State.readX]

@[simp] theorem exec_orrI (state : Arm64.State) (rd rn : Reg) (value : Addr) :
    Arm64.exec (.logical .x64 .orr false rd rn (.imm value)) state =
      {state.writeX rd (state.readX rn ||| value) true with pc := state.pc+4} := by
  simp [Arm64.execLogical,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.operand,show (Logic.orr != Logic.ands) = true from rfl]

@[simp] theorem exec_orrR (state : Arm64.State) (rd rn rm : Reg) :
    Arm64.exec (.logical .x64 .orr false rd rn (.shifted rm .lsl 0)) state =
      {state.writeX rd (state.readX rn ||| state.readX rm) with pc := state.pc+4} := by
  simp [Arm64.execLogical,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.operand,Arm64.shift]

@[simp] theorem exec_subI (state : Arm64.State) (rd rn : Reg) (value : Addr) :
    Arm64.exec (.addSub .x64 true false rd rn (.imm value)) state =
      {state.writeX rd (state.readX rn true-value) true with pc := state.pc+4} := by
  simp [Arm64.execAdd,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.operand,Lower.sub_value]

end SShape.Split.Control
