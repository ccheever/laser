import SDscan.Split.Line.ContextForms
import SDscan.Split.Line.ContextChecks

/-! [inferred] Immediate branch edges follow actual ISA PCs. Dynamic
register-return origins remain a separate source provenance obligation.
-- @ref LLP 0002.003#34-producers — connect finite CFG edges to concrete instruction execution.
-/
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def wordTarget (index : Nat) (off : Addr) : Nat := (BitVec.ofNat 64 (4*index)+off).toNat/4

theorem target_delta (index : Nat) (off : Addr)
    (grid : (BitVec.ofNat 64 (4*index)+off).toNat%4 = 0) :
    BitVec.ofNat 64 (4*index)+off = BitVec.ofNat 64 (4*wordTarget index off) := by
  have bound := (BitVec.ofNat 64 (4*index)+off).isLt
  unfold wordTarget
  apply BitVec.eq_of_toNat_eq
  rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  omega

theorem target_pc (index : Nat) (off base : Addr) (state : Arm64.State)
    (pc : state.pc = base+BitVec.ofNat 64 (4*index))
    (grid : (BitVec.ofNat 64 (4*index)+off).toNat%4 = 0) :
    state.pc+off = base+BitVec.ofNat 64 (4*wordTarget index off) := by
  rw [pc,BitVec.add_assoc,target_delta index off grid]

theorem next_pc (index : Nat) (base : Addr) (state : Arm64.State)
    (pc : state.pc = base+BitVec.ofNat 64 (4*index)) :
    state.pc+4 = base+BitVec.ofNat 64 (4*(index+1)) := by
  rw [pc,show 4*(index+1) = 4*index+4 by omega,BitVec.ofNat_add,BitVec.add_assoc]
  bv_omega

theorem branch_choices (condition : Bool) (index : Nat) (off base : Addr) (state : Arm64.State)
    (pc : state.pc = base+BitVec.ofNat 64 (4*index))
    (grid : (BitVec.ofNat 64 (4*index)+off).toNat%4 = 0) :
    ∃ next ∈ [index+1,wordTarget index off],
      (if condition then state.pc+off else state.pc+4) = base+BitVec.ofNat 64 (4*next) := by
  cases condition with
  | false => exact ⟨index+1,by simp,next_pc index base state pc⟩
  | true => exact ⟨wordTarget index off,by simp,target_pc index off base state pc grid⟩

theorem flow_nonreturn (instruction : Instr) (index : Nat) (base : Addr) (state : Arm64.State)
    (pc : state.pc = base+BitVec.ofNat 64 (4*index)) (grid : branchGrid index instruction = true)
    (ordinary : ∀ rn returned, instruction ≠ .branchReg rn returned) :
    ∃ next ∈ successors demandData.calls index instruction,
      (Arm64.exec instruction state).pc = base+BitVec.ofNat 64 (4*next) := by
  cases instruction with
  | branch link off =>
    refine ⟨wordTarget index off,by simp [successors,wordTarget],?_⟩
    cases link <;> exact target_pc index off base state pc (of_decide_eq_true grid)
  | branchCond cond off => exact branch_choices _ index off base state pc (of_decide_eq_true grid)
  | compareBranch width nonzero rt off => exact branch_choices _ index off base state pc (of_decide_eq_true grid)
  | testBranch nonzero rt bit off => exact branch_choices _ index off base state pc (of_decide_eq_true grid)
  | branchReg rn returned => exact False.elim (ordinary rn returned rfl)
  | _ => exact ⟨index+1,by simp only [successors,List.mem_singleton],next_pc index base state pc⟩

theorem index_unique (base : Addr) (left right : Nat) (leftBound : left ≤ 4423) (rightBound : right ≤ 4423)
    (same : base+BitVec.ofNat 64 (4*left) = base+BitVec.ofNat 64 (4*right)) : left = right := by
  bv_omega

def ReturnOrigin (base host value : Addr) : Prop := value = host ∨
  ∃ call ∈ demandData.calls, value = base+BitVec.ofNat 64 (4*(call+1))

#print axioms flow_nonreturn
#print axioms index_unique
end SDscan.Split.Line
