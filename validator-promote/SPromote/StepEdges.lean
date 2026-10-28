import SPromote.StepMembers
import SPromote.CallEdge
import SPromote.Chunk
import SPromote.InstanceBranch

/-!
[inferred] Exhaustive one-source-instruction simulation on the checked image.
The only dynamic footprint premise is explicit source primitive scope; all
placement, control, rewrite and call-context facts come from checked tables.
-- @ref LLP 0002.003#118-s4-the-route — assemble generic executable cases without per-site semantic theorems.
-/
namespace SPromote.StepEdges
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def Result (frame code host : Addr) (context index : Nat)
    (source target : FragmentV1Machine.State) : Prop :=
  (∃ nextContext nextIndex, SuccessorBounds.Valid nextContext nextIndex ∧
    Boundary.Related frame code host nextContext nextIndex source target ∧
    (nextContext,nextIndex) ∈ (Context.rowAt context index).successors) ∨
  Boundary.Returned frame code host source target

theorem execute (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (bounds : SuccessorBounds.Valid context index) (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Boundary.Related frame code host context index source target)
    (primitive : AccessClass.Primitive frame code Context.proposal.taken (Context.sourceInstruction index) source) :
    ∃ instructions, Chunk.Code context index instructions ∧
      Result frame code host context index (Word.exec (Context.sourceInstruction index) source) (Word.execute instructions target) := by
  by_cases pure : PureSound.supported (Context.sourceInstruction index) = true
  · have next := Step.sequential_bounds context index _ bounds rfl (Step.pure_sequential _ pure) related.reachable related.linkReachable
    exact ⟨_,.single (CheckedEdges.pure_not_call _ pure),Or.inl ⟨context,index+1,next,ExactPure.execute frame code host context index source target
      bounds.contextBound bounds.lower bounds.upper pure related,
      StepMembers.sequential context index _ bounds rfl (Step.pure_sequential _ pure) related.reachable related.linkReachable⟩⟩
  by_cases control : ControlBoundary.supported (Context.sourceInstruction index) = true
  · have step := InstanceBranch.execute frame code host context index source target bounds.contextBound bounds.lower bounds.upper control related
    exact ⟨_,.single (InstanceBranch.not_call _ control),Or.inl ⟨context,_,step.1,step.2,StepMembers.branch frame code host context index source target bounds control related⟩⟩
  have form := FormsSound.checked index (SuccessorBounds.source context index bounds)
  cases actual : Context.sourceInstruction index with
  | branch link offset =>
    cases link with
    | false => exact False.elim (control (by rw [actual]; rfl))
    | true =>
      rw [←actual]
      obtain ⟨child,entry,next,step,member⟩ := CallEdge.execute frame code host context index source target offset
        bounds.contextBound bounds.lower bounds.upper actual nowrap related
      exact ⟨_,.call offset actual,Or.inl ⟨child,entry,next,step,member⟩⟩
  | branchCond condition offset => exact False.elim (control (by rw [actual]; rfl))
  | compareBranch width nonzero register offset => exact False.elim (control (by rw [actual]; rfl))
  | testBranch nonzero register bit offset => exact False.elim (control (by rw [actual]; rfl))
  | branchReg register returned =>
    rw [←actual]
    rw [actual] at form
    change (decide (register.toNat = 30) && returned) = true at form
    simp only [Bool.and_eq_true,decide_eq_true_eq] at form
    have registerEq : register = (30 : Arm64.Reg) := by
      apply BitVec.eq_of_toNat_eq
      rw [show (30 : Arm64.Reg).toNat = (30 : Nat) from rfl]
      exact form.1
    have actual : Context.sourceInstruction index = .branchReg 30 true := by rw [actual,registerEq,form.2]
    cases selected : (Context.frame context).parent with
    | none =>
      exact ⟨_,.single (by rw [actual]; rfl),Or.inr (InstanceReturn.root frame code host context index source target
        bounds.contextBound bounds.lower bounds.upper actual selected related)⟩
    | some pair =>
      obtain ⟨parent,call⟩ := pair
      have step := InstanceReturn.parent frame code host context index parent call source target bounds.contextBound bounds.lower bounds.upper
        actual selected nowrap related
      exact ⟨_,.resume parent call actual selected,Or.inl ⟨parent,call+1,step.1,step.2,StepMembers.returned context index parent call bounds actual selected⟩⟩
  | adr page register offset =>
    rw [actual] at form
    cases page with
    | true => contradiction
    | false =>
      rw [←actual]
      have registerBound : register.toNat < 31 := of_decide_eq_true form
      let rt : Fin 31 := ⟨register.toNat,registerBound⟩
      have actual : Context.sourceInstruction index = .adr false (Recipe.reg rt) offset := by
        rw [actual,PrivateForm.register register registerBound]
      have next := Step.sequential_bounds context index _ bounds actual rfl related.reachable related.linkReachable
      exact ⟨_,.single (by rw [actual]; rfl),Or.inl ⟨context,index+1,next,InstanceAdr.execute frame code host context index source target rt offset
        bounds.contextBound bounds.lower bounds.upper actual related,
        StepMembers.sequential context index _ bounds actual rfl related.reachable related.linkReachable⟩⟩
  | memory load size register base address =>
    rw [actual] at form
    cases address with
    | pre offset => contradiction
    | post offset => contradiction
    | reg input extend amount => contradiction
    | offset offset =>
      rw [←actual]
      simp only [Forms.check,Bool.and_eq_true,Bool.or_eq_true,decide_eq_true_eq] at form
      let rt : Fin 31 := ⟨register.toNat,form.1.1.2⟩
      let rn : Fin 31 := ⟨base.toNat,form.1.2⟩
      have typed : Context.sourceInstruction index = .memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset) := by
        exact actual.trans ((congrArg (fun r => Arm64.Instr.memory load size r base (.offset offset))
          (PrivateForm.register register form.1.1.2)).trans
          (congrArg (fun r => Arm64.Instr.memory load size (Recipe.reg rt) r (.offset offset))
            (PrivateForm.register base form.1.2)))
      by_cases direct : rn.val = 6
      · have baseEq : Recipe.reg rn = (6 : Arm64.Reg) := by
          apply BitVec.eq_of_toNat_eq
          rw [Recipe.reg_toNat,show (6 : Arm64.Reg).toNat = (6 : Nat) from rfl]
          exact direct
        have typed : Context.sourceInstruction index = .memory load size (Recipe.reg rt) 6 (.offset offset) := by simpa only [baseEq] using typed
        have step := PrivateForm.execute frame code host context index source target load size rt offset
          bounds.contextBound bounds.lower bounds.upper typed nowrap related
        exact ⟨_,.single (by rw [typed]; rfl),Or.inl ⟨context,index+1,step.1,step.2,
          StepMembers.sequential context index _ bounds typed (by cases load <;> rfl) related.reachable related.linkReachable⟩⟩
      · have classified : AccessClass.Classified frame code Context.proposal.taken ⟨load,source.machine.x rn+offset,size.bytes⟩ := by
          apply PrimitiveMemory.classified frame code Context.proposal.taken source load size rt rn offset direct
          rw [←typed]
          exact primitive
        have next := Step.sequential_bounds context index _ bounds typed (by cases load <;> rfl) related.reachable related.linkReachable
        exact ⟨_,.single (by rw [typed]; rfl),Or.inl ⟨context,index+1,next,InstanceMemory.execute frame code host context index source target load size rt rn offset
          bounds.contextBound bounds.lower bounds.upper typed direct nowrap related classified,
          StepMembers.sequential context index _ bounds typed (by cases load <;> rfl) related.reachable related.linkReachable⟩⟩
  | _ =>
    first
    | exact False.elim (pure (by rw [actual]; rfl))
    | rw [actual] at form; contradiction

#print axioms execute
end SPromote.StepEdges
