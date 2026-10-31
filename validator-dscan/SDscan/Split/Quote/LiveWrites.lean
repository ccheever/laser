import SDscan.Split.Quote.PureLive

/-! [inferred] Register updates compose with the checked seven-bit demand.
Memory equality is intentionally absent: source and target have different
immutable instruction bytes at the patched locations.
-- @ref LLP 0002.003#34-producers — frame only the live scalar and vector registers.
-/
namespace SDscan.Split.Quote
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem RegisterAgree.weaken {before after : Nat} {s t : State} (same : RegisterAgree before s t)
    (carry : LiveBits.Included after before) : RegisterAgree after s t := by
  refine ⟨same.pc,same.stack,same.flags,?_,?_⟩
  · intro r wanted
    apply same.registers.1 r
    rcases wanted with different | needed
    · exact Or.inl different
    · exact Or.inr (carry 0 (by decide) needed)
  · intro r wanted
    apply same.registers.2 r
    rcases wanted with high | needed
    · exact Or.inl high
    · by_cases high : 6 ≤ r.val
      · exact Or.inl high
      · exact Or.inr (carry (r.val+1) (by omega) needed)

theorem RegisterAgree.reheap {mask : Nat} {s t : State} (same : RegisterAgree mask s t) (m n : Mem) :
    RegisterAgree mask {s with mem := m} {t with mem := n} :=
  ⟨same.pc,same.stack,same.flags,same.registers⟩

theorem RegisterAgree.advance {mask : Nat} {s t : State} (same : RegisterAgree mask s t) :
    RegisterAgree mask {s with pc := s.pc+4} {t with pc := t.pc+4} := by
  exact ⟨congrArg (·+4) same.pc,same.stack,same.flags,same.registers⟩

theorem RegisterAgree.withPC {mask : Nat} {s t : State} (same : RegisterAgree mask s t)
    (left right : Addr) (equal : left = right) :
    RegisterAgree mask {s with pc := left} {t with pc := right} :=
  ⟨equal,same.stack,same.flags,same.registers⟩

theorem gp_bit (r : Reg) : (Dead.gp r).testBit 0 = (r == 8) := by
  unfold Dead.gp
  split <;> simp_all

theorem vec_bit (r : Reg) (i : Nat) :
    (Dead.vec r).testBit i = (decide (r.toNat < 6) && decide (r.toNat+1 = i)) := by
  by_cases low : r.toNat < 6
  · simp [Dead.vec,low,Nat.testBit_two_pow,eq_comm]
  · simp [Dead.vec,low]

theorem RegisterAgree.writeX {before after : Nat} {s t : State} (same : RegisterAgree before s t)
    (r : Reg) (left right : Addr) (value : left = right)
    (carry : ∀ bit, bit < 7 → after.testBit bit = true → (Dead.gp r).testBit bit = false → before.testBit bit = true) :
    RegisterAgree after (s.writeX r left) (t.writeX r right) := by
  subst right
  refine ⟨?_,?_,?_,?_,?_⟩
  · unfold State.writeX; split <;> exact same.pc
  · simp only [scratch_write_sp]; exact same.stack
  · unfold State.writeX; split <;> exact same.flags
  · intro q wanted
    by_cases written : q.val = r.toNat
    · have valid : r.toNat < 31 := by have := q.isLt; omega
      simp only [State.writeX,valid,↓reduceDIte,written,ite_true]
    · have prior : s.x q = t.x q := by
        apply same.registers.1 q
        rcases wanted with other | needed
        · exact Or.inl other
        · by_cases eight : q.val = 8
          · have notReg : r ≠ 8#5 := by intro eq; have eqNat := congrArg BitVec.toNat eq; change r.toNat = 8 at eqNat; omega
            exact Or.inr (carry 0 (by decide) needed (by rw [gp_bit]; simp [notReg,beq_iff_eq]))
          · exact Or.inl eight
      by_cases valid : r.toNat < 31
      · simpa only [State.writeX,valid,↓reduceDIte,written,ite_false] using prior
      · simpa only [State.writeX,valid,↓reduceDIte,↓reduceIte,Bool.false_eq_true,ite_false] using prior
  · intro q wanted
    rw [scratch_write_v,scratch_write_v]
    apply same.registers.2 q
    rcases wanted with high | needed
    · exact Or.inl high
    · by_cases high : 6 ≤ q.val
      · exact Or.inl high
      · have index : q.val+1 < 7 := by omega
        have absent : (Dead.gp r).testBit (q.val+1) = false := by
          unfold Dead.gp
          split
          · change (2^0).testBit (q.val+1) = false
            rw [Nat.testBit_two_pow]
            simp [show 0 ≠ q.val+1 by omega,show q.val+1 ≠ 0 by omega]
          · simp
        exact Or.inr (carry (q.val+1) index needed absent)

theorem RegisterAgree.writeV {before after : Nat} {s t : State} (same : RegisterAgree before s t)
    (r : Reg) (left right : BitVec 128) (value : left = right)
    (carry : ∀ bit, bit < 7 → after.testBit bit = true → (Dead.vec r).testBit bit = false → before.testBit bit = true) :
    RegisterAgree after (s.writeV r left) (t.writeV r right) := by
  subst right
  refine ⟨same.pc,same.stack,same.flags,?_,?_⟩
  · intro q wanted
    apply same.registers.1 q
    rcases wanted with other | needed
    · exact Or.inl other
    · exact Or.inr (carry 0 (by decide) needed (by rw [vec_bit]; simp))
  · intro q wanted
    by_cases written : q.val = r.toNat
    · simp only [State.writeV,written,ite_true]
    · have prior : s.v q = t.v q := by
        apply same.registers.2 q
        rcases wanted with high | needed
        · exact Or.inl high
        · by_cases high : 6 ≤ q.val
          · exact Or.inl high
          · exact Or.inr (carry (q.val+1) (by omega) needed (by rw [vec_bit]; simp [written,eq_comm]))
      simpa only [State.writeV,written,ite_false] using prior

#print axioms RegisterAgree.writeX
#print axioms RegisterAgree.writeV
end SDscan.Split.Quote
