import SPromote.BranchInputs
import SPromote.FormsSound

/-!
[inferred] Relocated branch PCs map the actual chosen successor, including
fallthrough over the target point map.
-- @ref LLP 0002.003#118-s4-the-route — connect real branch predicates to actual promoted fetch addresses.
-/
namespace SPromote.BranchTarget
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem mapped (code : Addr) (index : Nat) (offset : Addr)
    (alignment : offset.toNat%4 = 0) (bound : BranchSound.destination index offset < 8967) :
    code+BitVec.ofNat 64 (TargetCheck.bytePoint (BitVec.ofNat 64 (4*index)+offset).toNat) =
      code+BitVec.ofNat 64 (4*Target.point (BranchSound.destination index offset)) := by
  rw [BranchSound.aligned index offset alignment,ControlLocations.code_point _ bound]

theorem conditional (code : Addr) (index : Nat) (offset : Addr) (predicate : Bool)
    (alignment : offset.toNat%4 = 0)
    (point : Target.point (index+1) = Target.point index+1)
    (bound : (if predicate then BranchSound.destination index offset else index+1) < 8967) :
    (if predicate then code+BitVec.ofNat 64 (TargetCheck.bytePoint (BitVec.ofNat 64 (4*index)+offset).toNat)
      else code+BitVec.ofNat 64 (4*(Target.point index+1))) =
    code+BitVec.ofNat 64 (4*Target.point (if predicate then BranchSound.destination index offset else index+1)) := by
  cases predicate with
  | false => simpa only [Bool.false_eq_true,ite_false,point] using (rfl : code+BitVec.ofNat 64 (4*(Target.point index+1)) = _)
  | true => exact mapped code index offset alignment bound

theorem pc (code : Addr) (index : Nat) (raw : Static.Row) (instruction : Arm64.Instr)
    (eligible : ControlBoundary.supported instruction = true) (form : Forms.check instruction = true)
    (shape : Static.effects instruction = some ⟨raw.uses,raw.definitions⟩)
    (source target : Arm64.State) (equal : PureSound.EqualInputs raw.uses source target)
    (stack : source.sp = target.sp) (pc : target.pc = code+BitVec.ofNat 64 (4*Target.point index))
    (point : Target.point (index+1) = Target.point index+1)
    (bound : BranchSound.next index source instruction < 8967) :
    (Arm64.exec (TargetCheck.relocated index (Target.point index) instruction) target).pc =
      code+BitVec.ofNat 64 (4*Target.point (BranchSound.next index source instruction)) := by
  have alignment := FormsSound.alignment instruction form
  have included := PureSound.input_subsets _ (BranchInputs.inputs instruction) [] ((BranchInputs.effects instruction eligible).symm.trans shape)
  cases instruction with
  | branch link offset =>
    cases link with
    | true => contradiction
    | false =>
      rw [Control.branch target code index (Target.point index) offset false pc]
      exact mapped code index offset (alignment offset (Or.inl ⟨false,rfl⟩)) bound
  | branchCond condition offset =>
    have flags := equal.2 (included 32 (by exact List.mem_cons_self))
    rw [Control.conditional_branch source target code index (Target.point index) condition offset flags pc]
    exact conditional code index offset (Arm64.condition source.flags condition)
      (alignment offset (Or.inr (Or.inl ⟨condition,rfl⟩))) point bound
  | compareBranch width nonzero register offset =>
    have read := PureSound.read_width raw.uses source target equal stack width register false included
    rw [Control.compare_branch source target code index (Target.point index) width nonzero register offset read pc]
    exact conditional code index offset ((source.read width register != 0) == nonzero)
      (alignment offset (Or.inr (Or.inr (Or.inl ⟨width,nonzero,register,rfl⟩)))) point bound
  | testBranch nonzero register bit offset =>
    have read := PureSound.read_input raw.uses source target equal register included
    rw [ControlFrame.test_branch source target code index (Target.point index) nonzero register bit offset read pc]
    exact conditional code index offset ((source.readX register).getLsbD bit == nonzero)
      (alignment offset (Or.inr (Or.inr (Or.inr ⟨nonzero,register,bit,rfl⟩)))) point bound
  | _ => contradiction

#print axioms pc
end SPromote.BranchTarget
