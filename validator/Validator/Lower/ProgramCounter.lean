import Validator.Lower.Structured

/-!
[inferred] Reusable PC accounting through forward conditional layouts. Offset
arithmetic is modular in the ISA, and the entry contract separately excludes wrap.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — program points in the relation.
-/
namespace Validator.Lower
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

@[simp] theorem cmp_pc (c : Showcase.Cond) (s : Arm64.State) :
    (Arm64.exec (cmp c) s).pc = s.pc + 4 := by simp [cmp]

theorem condition_inverse (f : Arm64.Flags) (op : Showcase.Cmp) :
    Arm64.condition f (condCode op ^^^ 1#4) = !Arm64.condition f (condCode op) := by
  cases op <;> simp [Arm64.condition, condCode]

@[simp] theorem branch_pc (s : Arm64.State) (off : Addr) :
    (Arm64.exec (.branch false off) s).pc = s.pc + off := rfl
@[simp] theorem branchCond_pc (s : Arm64.State) (cond : BitVec 4) (off : Addr) :
    (Arm64.exec (.branchCond cond off) s).pc =
      if Arm64.condition s.flags cond then s.pc + off else s.pc + 4 := rfl

theorem head_pc (s : Arm64.State) (c : Showcase.Cond) (off : Addr) :
    (execList [cmp c, .branchCond (condCode c.op ^^^ 1#4) off] s).pc =
      if c.eval (view s) then s.pc + 8 else s.pc + 4 + off := by
  simp [condition_inverse, cmp_condition]
  cases hc : c.eval (view s) <;> simp [BitVec.add_assoc]

theorem trace_pc (p : Showcase.Stmt) (h : loopFree p = true) (s : Arm64.State) :
    (execList (trace p s) s).pc = s.pc + BitVec.ofNat 64 (4*(code p).length) := by
  induction p generalizing s with
  | skip => simp [trace, code]
  | inst i => exact lower_pc i s
  | seq a b ia ib =>
    have hs : loopFree a = true ∧ loopFree b = true := by simpa [loopFree] using h
    simp [trace, code, ia hs.1, ib hs.2, Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]
  | ite c yes no iy ino =>
    have hs : loopFree yes = true ∧ loopFree no = true := by simpa [loopFree] using h
    cases no <;> rw [trace, code]
    all_goals simp only [isSkip, Bool.false_eq_true, ↓reduceIte]
    all_goals cases hc : c.eval (view s)
    all_goals try simp only [Bool.false_eq_true, ↓reduceIte, execList_append,
      execList_nil, List.length_append, List.length_cons, List.length_nil]
    all_goals try rw [iy hs.1]
    all_goals try rw [ino hs.2]
    all_goals try rw [head_pc]
    all_goals simp [execList_cons, branch_pc, iy hs.1,
      condition_inverse, cmp_condition, hc, Nat.mul_add, BitVec.ofNat_add,
      code, isSkip, BitVec.add_assoc]
    all_goals try simp only [← BitVec.add_assoc]
    all_goals try simp only [← BitVec.ofNat_add]
    all_goals try congr 1 <;> omega
  | «while» => contradiction

#print axioms cmp_pc
#print axioms condition_inverse
#print axioms branch_pc
#print axioms branchCond_pc
#print axioms head_pc
#print axioms trace_pc
end Validator.Lower
