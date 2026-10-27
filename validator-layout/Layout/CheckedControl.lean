import Layout.Paths

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] connect an accepted word-level branch edit to its actual semantic successors.
namespace Layout.CheckedControl
open Validator Arm64

theorem branchCond_edges (c : Certificate) (old new : Array (BitVec 32)) (o n : Nat)
    (cond cond' : BitVec 4) (off off' : BitVec 64)
    (decodedOld : old[o]?.bind decode = some (.branchCond cond off))
    (decodedNew : new[n]?.bind decode = some (.branchCond cond' off'))
    (checked : complement c old new o n = true) :
    cond.toNat < 14 ∧ cond' = cond ^^^ 1 ∧
      c.relocate (target (4*o) off) = some (4*n+4) ∧
      c.relocate (4*o+4) = some (target (4*n) off') := by
  simp only [complement,decodedOld,decodedNew,Bool.and_eq_true,beq_iff_eq,
    decide_eq_true_eq] at checked
  exact ⟨checked.1.1,checked.1.2,checked.2.1.1.2,checked.2.2⟩

theorem next_nat (pc : Addr) (word : Nat) (atPC : pc = BitVec.ofNat 64 (4*word))
    (bound : 4*word+4 < 2^64) : (pc+4).toNat = 4*word+4 := by
  rw [atPC]
  change (BitVec.ofNat 64 (4*word) + BitVec.ofNat 64 4).toNat = _
  rw [← BitVec.ofNat_add,BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound]

theorem branchCond_sound (c : Certificate) (old new : Array (BitVec 32)) (o n : Nat)
    (cond cond' : BitVec 4) (off off' : BitVec 64)
    (decodedOld : old[o]?.bind decode = some (.branchCond cond off))
    (decodedNew : new[n]?.bind decode = some (.branchCond cond' off'))
    (checked : complement c old new o n = true)
    (s t : Arm64.State) (oldPC : s.pc = BitVec.ofNat 64 (4*o))
    (newPC : t.pc = BitVec.ofNat 64 (4*n))
    (oldBound : 4*o+4 < 2^64) (newBound : 4*n+4 < 2^64)
    (flags : s.flags = t.flags) :
    c.relocate (exec (.branchCond cond off) s).pc.toNat =
      some (exec (.branchCond cond' off') t).pc.toNat := by
  obtain ⟨valid,rfl,taken,untaken⟩ := branchCond_edges c old new o n cond cond' off off'
    decodedOld decodedNew checked
  apply Paths.complemented_targets (fun a b => c.relocate a.toNat = some b.toNat)
    s t cond off off' valid flags
  · simpa only [target,oldPC,next_nat t.pc n newPC newBound] using taken
  · simpa only [target,newPC,next_nat s.pc o oldPC oldBound] using untaken

end Layout.CheckedControl
