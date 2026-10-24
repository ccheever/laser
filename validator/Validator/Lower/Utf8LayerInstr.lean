import Validator.Lower.Utf8LayerState
import Validator.Lower.ProgramCounter

/-!
[inferred] Generic simulations for the additive instruction subset, including
arbitrary register aliasing. Literal values remain explicit placement obligations.
-- @ref LLP 0002.003#34-producers — local instruction rules compose to the word gate.
-/
namespace Validator.Lower.Utf8Layer
open Showcase
open FragmentExt (LogicalImm64)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

@[simp] theorem cmp_view (c : Cond) (s : Arm64.State) (w : Arm64.Width) :
    view (Arm64.exec (Utf8Layout.cmp c w) s) = view s := by
  rcases c with ⟨op, lhs, rhs⟩
  cases rhs <;> cases w <;> simp [Utf8Layout.cmp, Utf8Layout.operand, Arm64.execAdd,
    Arm64.State.write, Arm64.Width.bits, Arm64.State.writeX, view]

@[simp] theorem cmp_condition (c : Cond) (s : Arm64.State) :
    Arm64.condition (Arm64.exec (Utf8Layout.cmp c) s).flags (Utf8Layout.cc c.op) = c.eval (view s) :=
  Lower.cmp_condition c s

theorem sub_zero32 (a b : BitVec 32) : (Arm64.addWithCarry a (~~~b) true).2.z = (a == b) := by
  change ((Arm64.addWithCarry a (~~~b) true).1 == 0) = _
  have h : (Arm64.addWithCarry a (~~~b) true).1 = a - b := by
    simp [Arm64.addWithCarry, BitVec.setWidth_add, BitVec.setWidth_setWidth_of_le,
      BitVec.sub_eq_add_neg, BitVec.neg_eq_not_add, BitVec.add_assoc]
  rw [h]
  simp [BEq.beq, BitVec.sub_eq_iff_eq_add]

theorem sub_carry32 (a b : BitVec 32) :
    (Arm64.addWithCarry a (~~~b) true).2.c = decide (b ≤ a) := by
  have ha := a.isLt
  have hb := b.isLt
  let wide := a.setWidth 33 + (~~~b).setWidth 33 + (1#33)
  have he : wide.toNat = a.toNat + (2^32-1-b.toNat) + 1 := by
    simp only [wide, BitVec.toNat_add, BitVec.toNat_setWidth, BitVec.toNat_not, BitVec.toNat_ofNat]
    omega
  change wide.getLsbD 32 = _
  change wide.toNat.testBit 32 = _
  rw [he, Nat.testBit_eq_decide_div_mod_eq]
  simp only [BitVec.le_def]
  congr 1
  apply propext
  omega

theorem condition_sub32 (op : Cmp) (a b : BitVec 32) :
    Arm64.condition (Arm64.addWithCarry a (~~~b) true).2 (Utf8Layout.cc op) =
      (match op with | .eq => a == b | .ne => a != b | .lo => decide (a < b) | .ls => decide (a ≤ b)) := by
  cases op <;> simp [Arm64.condition, Utf8Layout.cc, sub_zero32, sub_carry32,
    Bool.not_and, BitVec.le_def, BitVec.lt_def]
  all_goals apply Bool.eq_iff_iff.mpr
  all_goals simp only [Bool.not_eq_true', Bool.not_eq_false', Bool.or_eq_true,
    decide_eq_true_eq, decide_eq_false_iff_not, bne, beq_iff_eq]
  all_goals try simp only [← BitVec.toNat_inj] at *
  all_goals omega

@[simp] theorem operand32 (s : Arm64.State) (a : Arg) :
    Arm64.operand s .w32 (Utf8Layout.operand a) = (a.eval (view s)).setWidth 32 := by
  cases a <;> simp [Utf8Layout.operand, Arm64.operand, Arm64.shift, Arm64.State.read,
    Arm64.Width.bits, Arg.eval, BitVec.shiftLeft_zero, BitVec.setWidth_setWidth_of_le]

@[simp] theorem cmp_condition32 (c : Cond) (s : Arm64.State) :
    Arm64.condition (Arm64.exec (Utf8Layout.cmp c .w32) s).flags (Utf8Layout.cc c.op) =
      FragmentExt.Cond.eval32 (view s) c := by
  rcases c with ⟨op, lhs, rhs⟩
  simp [Utf8Layout.cmp, Arm64.execAdd, Arm64.State.read, Arm64.Width.bits,
    condition_sub32, FragmentExt.Cond.eval32]
  rfl

theorem cset32_correct (d : XReg) (c : Cond) (s : Arm64.State) :
    view (execList [Utf8Layout.cmp c .w32,
      .select .w32 .csinc (xr d) 31 31 (Utf8Layout.cc c.op ^^^ 1)] s) =
      (FragmentExt.Instr.cset32 d c).eval (view s) := by
  have hi : ∀ f, Arm64.condition f (Utf8Layout.cc c.op ^^^ 1) =
      !Arm64.condition f (Utf8Layout.cc c.op) := fun f => Lower.condition_inverse f c.op
  have hs (t : Arm64.State) :
      Arm64.exec (.select .w32 .csinc (xr d) 31 31 (Utf8Layout.cc c.op ^^^ 1)) t =
      {t.write .w32 (xr d) (if Arm64.condition t.flags (Utf8Layout.cc c.op ^^^ 1) then 0 else 1)
        with pc := t.pc+4} := rfl
  simp only [execList_cons, execList_nil, hs, view_pc, Arm64.State.write, Arm64.Width.bits,
    hi, cmp_condition32]
  cases hc : FragmentExt.Cond.eval32 (view s) c <;>
    simp [hc, FragmentExt.Instr.eval, cmp_view, Arm64.Width.bits]

theorem vxor_correct (d a b : VReg) (s : Arm64.State) :
    view (Arm64.exec (.vecLogical .eor (vr d) (vr a) (vr b)) s) =
      (FragmentExt.Instr.vxor d a b).eval (view s) := by
  simp [Arm64.execVecLogical, FragmentExt.Instr.eval]

theorem umax_correct (d a : VReg) (s : Arm64.State) :
    view (Arm64.exec (.vecReduce .umax (vr d) (vr a)) s) =
      (FragmentExt.Instr.umax d a).eval (view s) := by
  have h : Arm64.exec (.vecReduce .umax (vr d) (vr a)) s =
      {Arm64.execVecReduce s .umax (vr d) (vr a) with pc := s.pc+4} := rfl
  simp [h, Arm64.execVecReduce, FragmentExt.umax, FragmentExt.Instr.eval,
    Arm64.lane, Showcase.lane, gt_iff_lt]
  rfl

theorem fmov32_correct (d : XReg) (a : VReg) (s : Arm64.State) :
    view (Arm64.exec (.vecToGP .w32 32 (xr d) (vr a) 0) s) =
      (FragmentExt.Instr.fmov32 d a).eval (view s) := by
  simp [Arm64.State.write, Arm64.Width.bits, Arm64.lane, FragmentExt.Instr.eval]

theorem andImm_correct (d a : XReg) (mask : LogicalImm64) (s : Arm64.State) :
    view (Arm64.exec (.logical .x64 .and false (xr d) (xr a) (.imm mask.value)) s) =
      (FragmentExt.Instr.andImm d a mask).eval (view s) := by
  simp [Arm64.execLogical, Arm64.State.read, Arm64.State.write, Arm64.Width.bits,
    Arm64.operand, FragmentExt.Instr.eval]

theorem qload_correct (d : VReg) (a : XReg) (k : Fin 4096) (s : Arm64.State) :
    view (Arm64.exec (.memory true .q (vr d) (xr a) (.offset (BitVec.ofNat 64 (16*k.val)))) s) =
      (FragmentExt.Instr.vloadOffset d a k).eval (view s) := by
  simp [Arm64.execMemory, Arm64.address, Arm64.writeback, FragmentExt.Instr.eval]
  rfl

theorem base_correct (pool : List V128) (ps pc : Nat) (i : Showcase.Instr)
    (xs : List Arm64.Instr) (h : Utf8Layout.lowerBase pool ps pc i = .ok xs)
    (s : Arm64.State)
    (hlit : ∀ d v, i = .vconst d v →
      s.mem.readLE (s.pc + Utf8Layout.offset pc (ps + 4*pool.findIdx (· == v))) 16 = v) :
    view (execList xs s) = i.eval (view s) := by
  cases i with
  | vconst d v =>
    simp only [Utf8Layout.lowerBase] at h
    split at h <;> simp_all only [Except.ok.injEq, reduceCtorEq]
    subst xs
    simp [Arm64.execLiteral, hlit d v rfl, Showcase.Instr.eval]
  | bin op d a b =>
    cases op <;> simp only [Utf8Layout.lowerBase, Except.ok.injEq, reduceCtorEq] at h
    subst xs
    simp [Arm64.execAdd, Arm64.State.read, Arm64.State.write, Arm64.Width.bits,
      Lower.add_value, Showcase.Instr.eval, Showcase.IntOp.eval]
  | vload d a =>
    simp only [Utf8Layout.lowerBase, Except.ok.injEq] at h
    subst xs
    simp [Arm64.execMemory, Arm64.address, Arm64.writeback, Showcase.Instr.eval]
    rfl
  | splat d b =>
    simp only [Utf8Layout.lowerBase, Except.ok.injEq] at h
    subst xs
    simp [Lower.movi_value, Showcase.Instr.eval]
  | dup d a =>
    simp only [Utf8Layout.lowerBase, Except.ok.injEq] at h
    subst xs
    simp [Arm64.execVecDup, Lower.lanes_pack, Showcase.splat, Showcase.Instr.eval, BitVec.extractLsb']
  | vbin op d a b =>
    cases op <;> simp only [Utf8Layout.lowerBase, Except.ok.injEq] at h <;> subst xs <;>
      simp [Lower.compare_value, Arm64.execVecLogical, Showcase.Instr.eval, Showcase.VecOp.eval]
  | vext d a b k =>
    simp only [Utf8Layout.lowerBase, Except.ok.injEq] at h
    subst xs
    simp [Lower.vext_value, Showcase.Instr.eval]
  | vshr d a k =>
    simp only [Utf8Layout.lowerBase] at h
    split at h <;> simp only [Except.ok.injEq] at h <;> subst xs
    next hk =>
      simp [Arm64.execVecLogical, Showcase.Instr.eval, Showcase.vshr, hk,
        Showcase.mapBytes, ← Lower.lanes_pack]
      rw [Lower.lanes_pack]
      congr 1
      apply BitVec.eq_of_getLsbD_eq
      intro j hj
      rw [Showcase.pack_bits 8 16 (by decide) _ j hj]
      simp [Showcase.lane, Nat.div_add_mod, Nat.mod_lt j (by decide : 0 < 8)]
    next hk =>
      simp [Arm64.execVecShift, Lower.lanes_pack, Arm64.lane, Showcase.Instr.eval,
        Showcase.vshr, Showcase.mapBytes, Showcase.lane]
  | tbl d a b =>
    simp only [Utf8Layout.lowerBase, Except.ok.injEq] at h
    subst xs
    simp [Lower.tbl_value, Showcase.Instr.eval]
  | _ => simp [Utf8Layout.lowerBase] at h

theorem instr_correct (pool : List V128) (ps pc : Nat) (i : FragmentExt.Instr)
    (xs : List Arm64.Instr) (h : Utf8Layout.lowerInstr pool ps pc i = .ok xs)
    (s : Arm64.State)
    (hlit : ∀ d v, i = .base (.vconst d v) →
      s.mem.readLE (s.pc + Utf8Layout.offset pc (ps + 4*pool.findIdx (· == v))) 16 = v) :
    view (execList xs s) = i.eval (view s) := by
  cases i with
  | base i => exact base_correct pool ps pc i xs h s (by
      intro d v he
      exact hlit d v (congrArg FragmentExt.Instr.base he))
  | vxor d a b =>
    simp only [Utf8Layout.lowerInstr, Except.ok.injEq] at h
    subst xs
    exact vxor_correct d a b s
  | umax d a =>
    simp only [Utf8Layout.lowerInstr, Except.ok.injEq] at h
    subst xs
    exact umax_correct d a s
  | fmov32 d a =>
    simp only [Utf8Layout.lowerInstr, Except.ok.injEq] at h
    subst xs
    exact fmov32_correct d a s
  | andImm d a mask =>
    simp only [Utf8Layout.lowerInstr, Except.ok.injEq] at h
    subst xs
    exact andImm_correct d a mask s
  | vloadOffset d a k =>
    simp only [Utf8Layout.lowerInstr, Except.ok.injEq] at h
    subst xs
    exact qload_correct d a k s
  | cset32 d c =>
    simp only [Utf8Layout.lowerInstr, Except.ok.injEq] at h
    subst xs
    exact cset32_correct d c s

#print axioms instr_correct
#print axioms cset32_correct
#print axioms umax_correct
end Validator.Lower.Utf8Layer
