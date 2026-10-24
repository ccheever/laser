import Validator.Lower.ExecRules
import Validator.Lower.ScalarBridge
import Validator.Lower.VectorBridge

/-!
[inferred] Reusable lowering for register instructions, with reserved x24/v24.
Encoders are deliberately absent: IdentImage records literal words, and its
kernel decode theorem connects them to these instruction lists.
-- @ref LLP 0002.003#34-producers — uniform construct-to-instruction lowering.
-/
namespace Validator.Lower
open Showcase (XReg VReg)
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

@[simp] theorem readZR (s : Arm64.State) : s.readX 31#5 = 0#64 := rfl

@[simp] theorem scratch_readX (s : Arm64.State) (v : BitVec 64) :
    (s.writeX 24#5 v).readX 24#5 = v := by rfl
@[simp] theorem scratch_readV (s : Arm64.State) (v : BitVec 128) :
    (s.writeV 24#5 v).readV 24#5 = v := by rfl

@[simp] theorem logic_beq (a b : Arm64.Logic) : (a == b) = decide (a = b) := by
  cases a <;> cases b <;> rfl
@[simp] theorem size_beq (a rhs : Arm64.Size) : (a == rhs) = decide (a = rhs) := by
  cases a <;> cases rhs <;> rfl

def operand : Showcase.Arg → Arm64.Operand
  | .reg r => .shifted (xr r) .lsl 0
  | .imm v => .imm (v.setWidth 64)

def condCode : Showcase.Cmp → BitVec 4
  | .eq => 0 | .ne => 1 | .lo => 3 | .ls => 9

def cmp (c : Showcase.Cond) : Arm64.Instr :=
  .addSub .x64 true true 31 (xr c.lhs) (operand c.rhs)

def logic (op : Arm64.Logic) (d a : XReg) : Showcase.Arg → List Arm64.Instr
  | .reg b => [.logical .x64 op false (xr d) (xr a) (.shifted (xr b) .lsl 0)]
  | .imm b => [.moveWide .x64 .movz 24 (b.setWidth 16) 0,
      .logical .x64 op false (xr d) (xr a) (.shifted 24 .lsl 0)]

def lower : Showcase.Instr → List Arm64.Instr
  | .mov d (.reg a) => [.logical .x64 .orr false (xr d) 31 (.shifted (xr a) .lsl 0)]
  | .mov d (.imm v) => [.moveWide .x64 .movz (xr d) (v.setWidth 16) 0]
  | .movWide d v k => [.moveWide .x64 .movz (xr d) v (16*k.val)]
  | .bin .add d a b => [.addSub .x64 false false (xr d) (xr a) (operand b)]
  | .bin .sub d a b => [.addSub .x64 true false (xr d) (xr a) (operand b)]
  | .bin .and d a b => logic .and d a b
  | .bin .or d a b => logic .orr d a b
  | .bin .xor d a b => logic .eor d a b
  | .lsl d a k => [.bitfield .x64 false (xr d) (xr a) ((64-k.val)%64) (63-k.val)]
  | .lsr d a k => [.bitfield .x64 false (xr d) (xr a) k.val 63]
  | .ctz d a => [.bit .x64 .rbit (xr d) (xr a), .bit .x64 .clz (xr d) (xr d)]
  | .select d c a b => [cmp c, .select .x64 .csel (xr d) (xr a) (xr b) (condCode c.op)]
  | .load width d a => [.memory true (match width with | .b => .b | .w => .w | .x => .x) (xr d) (xr a) (.offset 0)]
  | .store width r a => [.memory false (match width with | .b => .b | .w => .w | .x => .x) (xr r) (xr a) (.offset 0)]
  | .vload d a => [.memory true .q (vr d) (xr a) (.offset 0)]
  | .vstore r a => [.memory false .q (vr r) (xr a) (.offset 0)]
  | .splat d b => [.vecMovi (vr d) b false]
  | .dup d r => [.vecDup (vr d) (xr r) none]
  | .vbin .eq d a b => [.vecCompare .eq (vr d) (vr a) (some (vr b))]
  | .vbin .gt d a b => [.vecCompare .hi (vr d) (vr a) (some (vr b))]
  | .vbin .ge d a b => [.vecCompare .hs (vr d) (vr a) (some (vr b))]
  | .vbin .and d a b => [.vecLogical .and (vr d) (vr a) (vr b)]
  | .vbin .or d a b => [.vecLogical .orr (vr d) (vr a) (vr b)]
  | .vbin .bic d a b => [.vecLogical .bic (vr d) (vr a) (vr b)]
  | .vnot d a => [.vecLogical .not (vr d) (vr a) 0]
  | .tbl d a b => [.vecTbl (vr d) (vr a) (vr b)]
  | .umov d a j => [.vecToGP .w32 8 (xr d) (vr a) j.val]
  | .vconst d _ => [.literal true (vr d) 4]
  | .vshr d a k => if k.val = 0 then [.vecLogical .orr (vr d) (vr a) (vr a)]
      else [.vecShift false 8 (vr d) (vr a) k.val]
  | .vext d a b k => [.vecExt (vr d) (vr a) (vr b) k.val]
  | .shrn d a => [.vecShrn 24 (vr a) 4, .vecToGP .x64 64 (xr d) 24 0]

def Correct (i : Showcase.Instr) : Prop :=
  match i with
  | .vconst _ v => ∀ s, s.mem.readLE (s.pc + 4) 16 = v →
      view (execList (lower i) s) = i.eval (view s)
  | _ => ∀ s, view (execList (lower i) s) = i.eval (view s)

@[simp] theorem operand_value (s : Arm64.State) (a : Showcase.Arg) :
    Arm64.operand s .x64 (operand a) = a.eval (view s) := by
  cases a <;> simp [operand, Arm64.operand, Arm64.shift, BitVec.shiftLeft_zero, Arm64.State.read,
    Arm64.Width.bits, Showcase.Arg.eval]

theorem mov_correct (d : XReg) (a : Showcase.Arg) : Correct (.mov d a) := by
  intro s
  cases a <;> simp [lower, Arm64.execLogical, Arm64.execMoveWide,
    Arm64.operand, Arm64.shift, BitVec.shiftLeft_zero, Arm64.State.read, Arm64.State.write, Arm64.Width.bits,
    Showcase.Instr.eval, Showcase.Arg.eval,
    BitVec.ofNat_eq_ofNat]

theorem movWide_correct (d : XReg) (v : BitVec 16) (k : Fin 4) : Correct (.movWide d v k) := by
  intro s
  simp [lower, Arm64.execMoveWide, Arm64.State.write, Arm64.Width.bits,
    Showcase.Instr.eval]

theorem add_correct (d a : XReg) (b : Showcase.Arg) : Correct (.bin .add d a b) := by
  intro s
  cases b <;> simp [lower, Arm64.execAdd, Arm64.State.read, Arm64.State.write,
    Arm64.Width.bits, operand, add_value, Arm64.operand, Arm64.shift, BitVec.shiftLeft_zero,
    Showcase.Instr.eval, Showcase.IntOp.eval, Showcase.Arg.eval]

theorem sub_correct (d a : XReg) (b : Showcase.Arg) : Correct (.bin .sub d a b) := by
  intro s
  cases b <;> simp [lower, Arm64.execAdd, Arm64.State.read, Arm64.State.write,
    Arm64.Width.bits, operand, sub_value, Arm64.operand, Arm64.shift, BitVec.shiftLeft_zero,
    Showcase.Instr.eval, Showcase.IntOp.eval, Showcase.Arg.eval]

theorem lsl_correct (d a : XReg) (k : Fin 64) : Correct (.lsl d a k) := by
  intro s
  simp [lower, lsl_value, Showcase.Instr.eval]

theorem lsr_correct (d a : XReg) (k : Fin 64) : Correct (.lsr d a k) := by
  intro s
  simp [lower, lsr_value, Showcase.Instr.eval]

theorem splat_correct (d : VReg) (b : Byte) : Correct (.splat d b) := by
  intro s
  simp [lower, movi_value, Showcase.Instr.eval]

theorem vbin_correct (op : Showcase.VecOp) (d a b : VReg) : Correct (.vbin op d a b) := by
  intro s
  cases op <;> simp [lower, compare_value, Arm64.execVecLogical,
    Showcase.Instr.eval, Showcase.VecOp.eval]

theorem vnot_correct (d a : VReg) : Correct (.vnot d a) := by
  intro s
  simp [lower, Arm64.execVecLogical, Showcase.Instr.eval]

theorem load_correct (width : Showcase.Width) (d a : XReg) : Correct (.load width d a) := by
  intro s
  cases width <;> simp [lower, Arm64.execMemory, Arm64.address,
    Arm64.writeback, Arm64.Size.bytes, Showcase.Instr.eval, Showcase.Width.bytes]
  all_goals rfl

theorem store_correct (width : Showcase.Width) (r a : XReg) : Correct (.store width r a) := by
  intro s
  cases width <;> simp [lower, Arm64.execMemory, Arm64.address,
    Arm64.writeback, Arm64.Size.bytes, Showcase.Instr.eval, Showcase.Width.bytes,
    BitVec.setWidth_setWidth_of_le]
  all_goals rfl

theorem vload_correct (d : VReg) (a : XReg) : Correct (.vload d a) := by
  intro s
  simp [lower, Arm64.execMemory, Arm64.address,
    Arm64.writeback, Showcase.Instr.eval]
  rfl

theorem vstore_correct (r : VReg) (a : XReg) : Correct (.vstore r a) := by
  intro s
  simp [lower, Arm64.execMemory, Arm64.address,
    Arm64.writeback, Arm64.Size.bytes, Showcase.Instr.eval, view]

theorem logic_correct (op : Arm64.Logic) (hop : op ≠ .ands) (d a : XReg)
    (b : Showcase.Arg) (value : BitVec 64 → BitVec 64 → BitVec 64)
    (hv : ∀ x y, (match op with | .and | .ands => x &&& y | .orr => x ||| y | .eor => x ^^^ y) = value x y) :
    ∀ s, view (execList (logic op d a b) s) =
      (view s).setX d (value ((view s).x a) (b.eval (view s))) := by
  intro s
  have he : (op == .ands) = false := by simp [hop]
  cases b <;> simp [logic, Arm64.execLogical, Arm64.execMoveWide, he,
    Arm64.State.read, Arm64.State.write, Arm64.Width.bits, Arm64.operand, Arm64.shift,
    BitVec.shiftLeft_zero, Showcase.Arg.eval]
  all_goals cases op <;> simp_all

theorem ctz_correct (d a : XReg) : Correct (.ctz d a) := by
  intro s
  simp [lower, Arm64.execBit, Arm64.State.read, Arm64.State.write, Arm64.Width.bits,
    Arm64.State.readX, Arm64.State.writeX, xr, view, Showcase.State.setX,
    Showcase.Instr.eval, BitVec.ctz_eq_reverse_clz, BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt (show d.val < 32 by omega), Nat.mod_eq_of_lt (show a.val < 32 by omega),
    show d.val < 31 by omega, show a.val < 31 by omega, Fin.ext_iff]
  funext r
  split <;> simp_all

theorem shrn_correct (d : XReg) (a : VReg) : Correct (.shrn d a) := by
  intro s
  simp [lower, shrn_value, Arm64.State.write, Arm64.Width.bits, Arm64.lane,
    Showcase.Instr.eval, BitVec.extractLsb'_setWidth_of_le]


theorem dup_correct (d : VReg) (r : XReg) : Correct (.dup d r) := by
  intro s
  simp [lower, Arm64.execVecDup, lanes_pack, Showcase.splat, Showcase.Instr.eval,
    BitVec.extractLsb']

theorem umov_correct (d : XReg) (a : VReg) (j : Fin 16) : Correct (.umov d a j) := by
  intro s
  simp [lower, Showcase.Instr.eval, Arm64.State.write, Arm64.Width.bits,
    Arm64.lane, Showcase.lane, BitVec.setWidth_setWidth_of_le]

theorem vconst_correct (d : VReg) (v : BitVec 128) : Correct (.vconst d v) := by
  intro s h
  simp only [lower, execList_cons, execList_nil, exec_literal, view_pc, Arm64.execLiteral, readV, writeV]
  rw [h]
  simp [Showcase.Instr.eval]

/-- [inferred] A relocated literal load; the producer supplies its in-image pool offset. -/
def lowerLiteral (d : VReg) (off : Addr) : Arm64.Instr := .literal true (vr d) off

theorem vconst_correct_at (d : VReg) (v : BitVec 128) (off : Addr) (s : Arm64.State)
    (h : s.mem.readLE (s.pc+off) 16 = v) :
    view (Arm64.exec (lowerLiteral d off) s) = Showcase.Instr.eval (view s) (.vconst d v) := by
  simp only [lowerLiteral,exec_literal,view_pc,Arm64.execLiteral]
  rw [h]
  simp [Showcase.Instr.eval]

/-- [observed] Each allocated vector register has a decoded LDR Q literal encoding. -/
theorem literal_encoding : ∀ d : VReg,
    Arm64.decode (0x9c000040#32 ||| (vr d).setWidth 32) = some (lowerLiteral d 8) := by decide

theorem vshr_correct (d a : VReg) (k : Fin 8) : Correct (.vshr d a k) := by
  intro s
  by_cases hk : k.val = 0
  · simp [lower, hk, Arm64.execVecLogical, Showcase.Instr.eval, Showcase.vshr,
      Showcase.mapBytes, ← lanes_pack, Arm64.lane]
    rw [lanes_pack]
    congr 1
    apply BitVec.eq_of_getLsbD_eq
    intro j hj
    rw [Showcase.pack_bits 8 16 (by decide) _ j hj]
    simp [Showcase.lane, BitVec.getLsbD_extractLsb', Nat.div_add_mod, Nat.mod_lt j (by decide : 0 < 8)]
  · simp [lower, hk, Arm64.execVecShift, lanes_pack, Arm64.lane,
      Showcase.Instr.eval, Showcase.vshr, Showcase.mapBytes, Showcase.lane]

theorem vext_value (a b : BitVec 128) (k : Fin 16) :
    ((b ++ a) >>> (8*k.val)).setWidth 128 = Showcase.vext a b k.val := by
  apply BitVec.eq_of_getLsbD_eq
  intro j hj
  rw [Showcase.vext, Showcase.pack_bits 8 16 (by decide) _ j hj]
  simp only [BitVec.getLsbD_setWidth, hj, decide_true, Bool.true_and,
    BitVec.getLsbD_ushiftRight, BitVec.getLsbD_append, Nat.add_comm (8*k.val) j]
  by_cases h : j/8+k.val < 16
  · simp [h, Showcase.lane, BitVec.getLsbD_extractLsb', BitVec.getLsbD_append,
      show j+8*k.val < 128 by omega, show j%8 < 8 by omega,
      show 8*(j/8+k.val)+j%8 = j+8*k.val by omega]
  · simp [h, Showcase.lane, BitVec.getLsbD_extractLsb', BitVec.getLsbD_append,
      show ¬j+8*k.val < 128 by omega, show j%8 < 8 by omega,
      show 8*(j/8+k.val-16)+j%8 = j+8*k.val-128 by omega]

theorem vext_correct (d a b : VReg) (k : Fin 16) : Correct (.vext d a b k) := by
  intro s
  simp [lower, vext_value, Showcase.Instr.eval]

end Validator.Lower
