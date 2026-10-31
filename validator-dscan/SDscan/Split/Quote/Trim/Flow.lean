import SDscan.Split.Quote.Trim.Data

/-! [inferred] The trimmer's direct control stays in its physical body until
its result store. The chosen successor is the actual branch predicate.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — connect numeric transition checks to actual source futures.
-/
namespace SDscan.Split.Quote.Trim
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem index_flow (i : Nat) (state : Arm64.State) (base : Addr)
    (pc : state.pc = base+BitVec.ofNat 64 (4*i))
    (direct : registerBranch (Dead.code i) = false) (aligned : branchOffsetCheck (Dead.code i) = true) :
    nextIndex i state ∈ Dead.next i ∧
    (Arm64.exec (Dead.code i) state).pc = base+BitVec.ofNat 64 (4*nextIndex i state) := by
  unfold nextIndex Dead.next
  generalize actual : Dead.code i = instruction at direct aligned ⊢
  have advance : state.pc+4 = base+BitVec.ofNat 64 (4*(i+1)) := by
    rw [pc]
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  cases instruction with
  | branch link off =>
    have multiple : off.toNat%4 = 0 := of_decide_eq_true aligned
    refine ⟨by simp,?_⟩
    rw [destination_word i off multiple]
    cases link <;> simp [Arm64.exec,pc,BitVec.add_assoc]
  | branchCond cond off =>
    have multiple : off.toNat%4 = 0 := of_decide_eq_true aligned
    cases chosen : Arm64.condition state.flags cond
    · refine ⟨?_,?_⟩
      · simp only [chosen,Bool.false_eq_true,ite_false]
        exact List.mem_cons_self
      simpa only [Arm64.exec,chosen,Bool.false_eq_true,ite_false] using advance
    · refine ⟨?_,?_⟩
      · simp only [chosen,ite_true]
        exact List.mem_cons_of_mem _ List.mem_cons_self
      simp only [Arm64.exec,chosen,ite_true]
      rw [destination_word i off multiple,pc,BitVec.add_assoc]
  | compareBranch width nz r off =>
    have multiple : off.toNat%4 = 0 := of_decide_eq_true aligned
    cases chosen : (state.read width r != 0) == nz
    · refine ⟨?_,?_⟩
      · simp only [chosen,Bool.false_eq_true,ite_false]
        exact List.mem_cons_self
      simpa only [Arm64.exec,chosen,Bool.false_eq_true,ite_false] using advance
    · refine ⟨?_,?_⟩
      · simp only [chosen,ite_true]
        exact List.mem_cons_of_mem _ List.mem_cons_self
      simp only [Arm64.exec,chosen,ite_true]
      rw [destination_word i off multiple,pc,BitVec.add_assoc]
  | testBranch nz r bit off =>
    have multiple : off.toNat%4 = 0 := of_decide_eq_true aligned
    cases chosen : (state.readX r).getLsbD bit == nz
    · refine ⟨?_,?_⟩
      · simp only [chosen,Bool.false_eq_true,ite_false]
        exact List.mem_cons_self
      simpa only [Arm64.exec,chosen,Bool.false_eq_true,ite_false] using advance
    · refine ⟨?_,?_⟩
      · simp only [chosen,ite_true]
        exact List.mem_cons_of_mem _ List.mem_cons_self
      simp only [Arm64.exec,chosen,ite_true]
      rw [destination_word i off multiple,pc,BitVec.add_assoc]
  | branchReg r ret => contradiction
  | _ => exact ⟨by simp,advance⟩

theorem region_checked : (List.range (1248-1066)).all (fun k =>
    let i := 1066+k
    registerBranch (Dead.code i) == false &&
      (Dead.next i).all (fun j => decide (1066 ≤ j ∧ j ≤ 1248))) = true := by decide +kernel

theorem region_flow (i : Nat) (lo : 1066 ≤ i) (hi : i < 1248) :
    registerBranch (Dead.code i) = false ∧ ∀ j ∈ Dead.next i, 1066 ≤ j ∧ j ≤ 1248 := by
  have member : i-1066 ∈ List.range (1248-1066) := List.mem_range.mpr (by omega)
  have check := List.all_eq_true.mp region_checked (i-1066) member
  have same : 1066+(i-1066) = i := by omega
  dsimp only at check
  rw [same] at check
  have parts := Bool.and_eq_true_iff.mp check
  exact ⟨beq_iff_eq.mp parts.1,fun j edge => of_decide_eq_true (List.all_eq_true.mp parts.2 j edge)⟩

end SDscan.Split.Quote.Trim
