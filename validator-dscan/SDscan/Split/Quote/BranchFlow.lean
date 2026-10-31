import SDscan.Split.Quote.OpenQuote

/-! [inferred] Immediate branches and straight-line words have their exact
static successor independent of memory values. Only register branches need
the source return-origin invariant.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — isolate indirect-return provenance from ordinary control semantics.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def branchOffsetCheck (instruction : Instr) : Bool := match instruction with
  | .branch _ off | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off => decide (off.toNat%4 = 0)
  | _ => true

def registerBranch (instruction : Instr) : Bool := match instruction with
  | .branchReg .. => true
  | _ => false

theorem destination_word (i : Nat) (off : Addr) (aligned : off.toNat%4 = 0) :
    BitVec.ofNat 64 (4*((BitVec.ofNat 64 (4*i)+off).toNat/4)) = BitVec.ofNat 64 (4*i)+off := by
  have zero : (BitVec.ofNat 64 (4*i)+off).toNat%4 = 0 := by
    simp only [BitVec.toNat_add,BitVec.toNat_ofNat]
    omega
  have value : 4*((BitVec.ofNat 64 (4*i)+off).toNat/4) = (BitVec.ofNat 64 (4*i)+off).toNat := by omega
  rw [value,BitVec.ofNat_toNat,BitVec.setWidth_eq]

theorem direct_flow (i : Nat) (state : Arm64.State) (base : Addr)
    (pc : state.pc = base+BitVec.ofNat 64 (4*i))
    (direct : registerBranch (Dead.code i) = false) (aligned : branchOffsetCheck (Dead.code i) = true) :
    ∃ j ∈ Dead.next i, (Arm64.exec (Dead.code i) state).pc = base+BitVec.ofNat 64 (4*j) := by
  unfold Dead.next
  generalize actual : Dead.code i = instruction at direct aligned ⊢
  have advance : state.pc+4 = base+BitVec.ofNat 64 (4*(i+1)) := by
    rw [pc]
    simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  cases instruction with
  | branch link off =>
    have multiple : off.toNat%4 = 0 := of_decide_eq_true aligned
    refine ⟨(BitVec.ofNat 64 (4*i)+off).toNat/4,by simp,?_⟩
    rw [destination_word i off multiple]
    cases link <;> simp [Arm64.exec,pc,BitVec.add_assoc]
  | branchCond condition off =>
    have multiple : off.toNat%4 = 0 := of_decide_eq_true aligned
    by_cases taken : Arm64.condition state.flags condition = true
    · refine ⟨(BitVec.ofNat 64 (4*i)+off).toNat/4,by simp,?_⟩
      simp only [Arm64.exec,taken,ite_true,pc,destination_word i off multiple,BitVec.add_assoc]
    · refine ⟨i+1,by simp,?_⟩
      simpa only [Arm64.exec,taken,Bool.false_eq_true,ite_false] using advance
  | compareBranch width nonzero r off =>
    have multiple : off.toNat%4 = 0 := of_decide_eq_true aligned
    simp only [Arm64.exec]
    split
    · exact ⟨(BitVec.ofNat 64 (4*i)+off).toNat/4,by simp,by rw [destination_word i off multiple,pc,BitVec.add_assoc]⟩
    · exact ⟨i+1,by simp,advance⟩
  | testBranch nonzero r bit off =>
    have multiple : off.toNat%4 = 0 := of_decide_eq_true aligned
    simp only [Arm64.exec]
    split
    · exact ⟨(BitVec.ofNat 64 (4*i)+off).toNat/4,by simp,by rw [destination_word i off multiple,pc,BitVec.add_assoc]⟩
    · exact ⟨i+1,by simp,advance⟩
  | branchReg r ret => contradiction
  | _ => exact ⟨i+1,by simp,advance⟩

end SDscan.Split.Quote
