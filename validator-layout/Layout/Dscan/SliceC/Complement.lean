import Layout.Dscan.SliceC.Control

/-! [inferred] Complemented terminators swap the two checked bounded edges.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — complements use the pinned NZCV and scalar operand semantics.
-/
namespace Layout.Dscan.SliceC
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

def Swapped (c : Certificate) (o n : Nat) (off off' : Addr) : Prop :=
  c.isLeader (target (4*o) off) = true ∧
  c.relocate (target (4*o) off) = some (4*n+4) ∧
  c.isLeader (4*o+4) = true ∧
  c.relocate (4*o+4) = some (target (4*n) off')

theorem swapped_edges {c : Candidate} (checked : check c = true)
    (oldBase newBase : Addr) (o n : Nat) (off off' : Addr)
    (swapped : Swapped c.map o n off off') (s t : Arm64.State)
    (oldPC : s.pc = oldBase+BitVec.ofNat 64 (4*o))
    (newPC : t.pc = newBase+BitVec.ofNat 64 (4*n)) :
    CodeRel c.map oldBase newBase (s.pc+off) (t.pc+4) ∧
      CodeRel c.map oldBase newBase (s.pc+4) (t.pc+off') := by
  constructor
  · exact edge checked oldBase newBase _ _ _ _ swapped.1 swapped.2.1
      (by rw [oldPC,target_at_base])
      (by rw [newPC]; simp [BitVec.ofNat_add,BitVec.add_assoc])
  · exact edge checked oldBase newBase _ _ _ _ swapped.2.2.1 swapped.2.2.2
      (by rw [oldPC]; simp [BitVec.ofNat_add,BitVec.add_assoc])
      (by rw [newPC,target_at_base])

theorem complement_execution {c : Candidate} (checked : check c = true)
    {resume : Addr → Addr → Prop} {oldPool newPool : Addr} {memory : Mem → Mem → Prop}
    (oldBase newBase : Addr) (o n : Nat) (i : Instr)
    (oldDecoded : oldWords[o]?.bind decode = some i)
    (accepted : complement c.map oldWords c.words o n = true)
    (env : AddressUse.Env) (typed : siteCheck env i = true)
    (s t : Arm64.State)
    (related : AddressUse.Related resume oldPool newPool memory env s t)
    (oldPC : s.pc = oldBase+BitVec.ofNat 64 (4*o))
    (newPC : t.pc = newBase+BitVec.ofNat 64 (4*n)) :
    ∃ j, c.words[n]?.bind decode = some j ∧ stepClass j = .flow ∧
      CodeRel c.map oldBase newBase (Arm64.exec i s).pc (Arm64.exec j t).pc := by
  unfold complement at accepted
  rw [oldDecoded] at accepted
  cases newDecoded : c.words[n]?.bind decode with
  | none =>
    rw [newDecoded] at accepted
    cases i <;> contradiction
  | some j =>
    rw [newDecoded] at accepted
    refine ⟨j,rfl,?_⟩
    cases i <;> cases j <;>
      simp only at accepted <;> try contradiction
    case branchCond.branchCond cond off cond' off' =>
      simp only [Bool.and_eq_true,beq_iff_eq,decide_eq_true_eq] at accepted
      have valid := accepted.1.1
      have polarity := accepted.1.2
      have swapped : Swapped c.map o n off off' :=
        ⟨accepted.2.1.1.1,accepted.2.1.1.2,accepted.2.1.2,accepted.2.2⟩
      have edges := swapped_edges checked oldBase newBase o n off off' swapped s t oldPC newPC
      refine ⟨rfl,?_⟩
      rw [polarity]
      exact Paths.complemented_targets _ s t cond off off' valid related.flags edges.1 edges.2
    case compareBranch.compareBranch w nz rt off w' nz' rt' off' =>
      simp only [Bool.and_eq_true,beq_iff_eq] at accepted
      have widths := accepted.1.1.1
      have polarity := accepted.1.1.2
      have registers := accepted.1.2
      have swapped : Swapped c.map o n off off' :=
        ⟨accepted.2.1.1.1,accepted.2.1.1.2,accepted.2.1.2,accepted.2.2⟩
      have edges := swapped_edges checked oldBase newBase o n off off' swapped s t oldPC newPC
      have data : tag env rt = .data := by simpa [siteCheck,site,checkRule] using typed
      have values := related.read_width rt data w
      refine ⟨rfl,?_⟩
      rw [←widths,polarity,←registers,complemented_compare]
      simp only [Arm64.exec,←values]
      cases take : (s.read w rt != 0) == nz
      · simpa [take] using edges.2
      · simpa [take] using edges.1
    case testBranch.testBranch nz rt bit off nz' rt' bit' off' =>
      simp only [Bool.and_eq_true,beq_iff_eq] at accepted
      have polarity := accepted.1.1.1
      have registers := accepted.1.1.2
      have bits := accepted.1.2
      have swapped : Swapped c.map o n off off' :=
        ⟨accepted.2.1.1.1,accepted.2.1.1.2,accepted.2.1.2,accepted.2.2⟩
      have edges := swapped_edges checked oldBase newBase o n off off' swapped s t oldPC newPC
      have data : tag env rt = .data := by simpa [siteCheck,site,checkRule] using typed
      have values := related.read_data rt data
      refine ⟨rfl,?_⟩
      rw [polarity,←registers,←bits,complemented_test]
      simp only [Arm64.exec,←values]
      cases take : (s.readX rt).getLsbD bit == nz
      · simpa [take] using edges.2
      · simpa [take] using edges.1

end Layout.Dscan.SliceC
