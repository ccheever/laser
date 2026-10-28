import Layout.PCRelation

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] connect accepted CBZ/CBNZ and TBZ/TBNZ complements to concrete relocated successors.
namespace Layout
open Validator Arm64

private theorem width_beq (a b : Width) (checked : (a == b) = true) : a = b := by
  cases a <;> cases b <;> first | rfl | cases checked

theorem complemented_compare_pc_checked (c : Certificate) (old new : Array (BitVec 32)) (o n : Nat)
    (w w' : Width) (nz nz' : Bool) (rt rt' : Reg) (off off' : Addr)
    (oldDecoded : old[o]?.bind decode = some (.compareBranch w nz rt off))
    (newDecoded : new[n]?.bind decode = some (.compareBranch w' nz' rt' off'))
    (checked : complement c old new o n = true) (oldBase newBase : Addr) (s t : Arm64.State)
    (oldPC : s.pc = oldBase+BitVec.ofNat 64 (4*o))
    (newPC : t.pc = newBase+BitVec.ofNat 64 (4*n)) (values : s.read w rt = t.read w rt) :
    PCRel c oldBase newBase (exec (.compareBranch w nz rt off) s).pc
      (exec (.compareBranch w' nz' rt' off') t).pc := by
  simp only [complement,oldDecoded,newDecoded,Bool.and_eq_true] at checked
  have widths := width_beq w w' checked.1.1.1
  have polarity := beq_iff_eq.mp checked.1.1.2
  have registers := beq_iff_eq.mp checked.1.2
  have taken := beq_iff_eq.mp checked.2.1.1.2
  have fall := beq_iff_eq.mp checked.2.2
  rw [← widths,polarity,← registers]
  apply complemented_compare_pc c oldBase newBase s t w nz rt off off' values
  · refine ⟨target (4*o) off,4*(n+1),by simpa [Nat.mul_add] using taken,?_,?_⟩
    · rw [oldPC,AddressUse.target_at_base]
    · rw [newPC,next_address]
  · refine ⟨4*(o+1),target (4*n) off',by simpa [Nat.mul_add] using fall,?_,?_⟩
    · rw [oldPC,next_address]
    · rw [newPC,AddressUse.target_at_base]

theorem complemented_test_pc_checked (c : Certificate) (old new : Array (BitVec 32)) (o n : Nat)
    (nz nz' : Bool) (rt rt' : Reg) (bit bit' : Nat) (off off' : Addr)
    (oldDecoded : old[o]?.bind decode = some (.testBranch nz rt bit off))
    (newDecoded : new[n]?.bind decode = some (.testBranch nz' rt' bit' off'))
    (checked : complement c old new o n = true) (oldBase newBase : Addr) (s t : Arm64.State)
    (oldPC : s.pc = oldBase+BitVec.ofNat 64 (4*o))
    (newPC : t.pc = newBase+BitVec.ofNat 64 (4*n)) (values : s.readX rt = t.readX rt) :
    PCRel c oldBase newBase (exec (.testBranch nz rt bit off) s).pc
      (exec (.testBranch nz' rt' bit' off') t).pc := by
  simp only [complement,oldDecoded,newDecoded,Bool.and_eq_true] at checked
  have polarity := beq_iff_eq.mp checked.1.1.1
  have registers := beq_iff_eq.mp checked.1.1.2
  have bits := beq_iff_eq.mp checked.1.2
  have taken := beq_iff_eq.mp checked.2.1.1.2
  have fall := beq_iff_eq.mp checked.2.2
  rw [polarity,← registers,← bits]
  apply complemented_test_pc c oldBase newBase s t nz rt bit off off' values
  · refine ⟨target (4*o) off,4*(n+1),by simpa [Nat.mul_add] using taken,?_,?_⟩
    · rw [oldPC,AddressUse.target_at_base]
    · rw [newPC,next_address]
  · refine ⟨4*(o+1),target (4*n) off',by simpa [Nat.mul_add] using fall,?_,?_⟩
    · rw [oldPC,next_address]
    · rw [newPC,AddressUse.target_at_base]

end Layout
