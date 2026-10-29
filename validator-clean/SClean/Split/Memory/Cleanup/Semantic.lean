import SClean.Split.Memory.Cleanup.Local
import SClean.Split.Memory.Cleanup.Form
import SPromote.PrivateForm

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] This module composes the row interpreters with the actual symbolic
step. The read obligation remains explicit until the global reached-state
invariant supplies its byte/borrowed-word/pool justification.
-- @ref LLP 0002.003#34-producers — connect checked symbolic steps to actual two-sided execution.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem pool_adr_row (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (values result : Symbolic.Pair) (index : Nat) (codeBase targetBase frame : Addr)
    (source target : Arm64.State) (rt : Reg) (offset : Addr) (next : Option Instr)
    (meaning : Meaning frame (codeBase+35940) (targetBase+24108) sourceRow.live targetRow.live values source target)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.adr false rt offset))
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow next = true)
    (sourcePC : source.pc = codeBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = targetBase+BitVec.ofNat 64 (4*Position.point index))
    (checked : Symbolic.step index sourceRow.out (.adr false rt offset) next values = some result) :
    Meaning frame (codeBase+35940) (targetBase+24108) sourceRow.out targetRow.out result
      (Arm64.exec (.adr false rt offset) source) (JointInterpretation.optional next target) := by
  change (if (BitVec.ofNat 64 (4*index)+offset).toNat = 4*8985 ∧ rt.toNat < 31 then
    match next with
    | some (.adr false other otherOffset) =>
      if other = rt ∧ (BitVec.ofNat 64 (4*Position.point index)+otherOffset).toNat = 4*6027 then
        some ⟨Symbolic.update values.source rt.toNat (Symbolic.atom 3 0 0),Symbolic.update values.target rt.toNat (Symbolic.atom 4 0 0)⟩
      else none
    | _ => none
    else none) = some result at checked
  split at checked
  · rename_i sourceShape
    split at checked
    · rename_i discarded other otherOffset
      split at checked
      · rename_i targetShape
        obtain ⟨sameRegister,targetShape⟩ := targetShape
        subst other
        cases checked
        obtain ⟨environment,bases,related⟩ := meaning
        obtain ⟨effect,targetEffects⟩ := TargetEffects.checked sourceRow nextDemand targetRow _ targetDemand
        let register : Fin 31 := ⟨rt.toNat,sourceShape.2⟩
        have registerEq : rt = Recipe.reg register := SPromote.PrivateForm.register rt sourceShape.2
        have sourceAddress : codeBase+35940 = source.pc+offset := by
          rw [sourcePC,BitVec.add_assoc]
          congr 1
          exact BitVec.eq_of_toNat_eq sourceShape.1.symm
        have targetAddress : targetBase+24108 = target.pc+otherOffset := by
          rw [targetPC,BitVec.add_assoc]
          congr 1
          exact BitVec.eq_of_toNat_eq targetShape.symm
        rw [registerEq] at sourceEffects targetEffects ⊢
        refine ⟨environment,bases,?_⟩
        simpa only [Recipe.reg_toNat,TargetEffects.row,JointInterpretation.optional] using JointADR.interpret sourceRow (TargetEffects.row sourceRow targetRow effect) values environment
          frame _ _ source target related bases register offset otherOffset sourceEffects targetEffects sourceAddress targetAddress
      · contradiction
    · contradiction
  · contradiction

theorem symbolic_row (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (instruction : Instr) (next : Option Instr) (values result : Symbolic.Pair) (index : Nat)
    (codeBase targetBase frame : Addr) (source target : Arm64.State)
    (sourceBase : source.x 6 = frame) (targetFrame : target.x 6 = frame) (nowrap : frame.toNat+25904 ≤ 2^64)
    (sourcePC : source.pc = codeBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = targetBase+BitVec.ofNat 64 (4*Position.point index))
    (stable : StepStability.Pair index values)
    (meaning : Meaning frame (codeBase+35940) (targetBase+24108) sourceRow.live targetRow.live values source target)
    (sourceDemand : Demand.rowCheck sourceRow instruction = true)
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow next = true)
    (sourceData : sourceRow.out.all DataDemand.data = true) (targetData : targetRow.out.all DataDemand.data = true)
    (sourceLinks : ∀ load offset, instruction = .memory load .x 30 6 (.offset offset) → offset.toNat ∈ Links.proposal.links)
    (targetLinks : ∀ candidate ∈ next.toList, ∀ load offset,
      candidate = .memory load .x 30 6 (.offset offset) → offset.toNat ∈ Links.proposal.links)
    (sourcePure : PureForms.check instruction = true)
    (targetPure : ∀ candidate ∈ next.toList, PureForms.check candidate = true)
    (form : formCheck instruction next = true)
    (reads : ∀ size (rt rn : Fin 31) offset, rn.val ≠ 6 →
      instruction = .memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset) →
      next = some instruction → rt.val ∈ targetRow.out →
      LoadInterpretation.value source size rn offset = LoadInterpretation.value target size rn offset)
    (checked : Symbolic.step index sourceRow.out instruction next values = some result) :
    Meaning frame (codeBase+35940) (targetBase+24108) sourceRow.out targetRow.out result
      (Arm64.exec instruction source) (JointInterpretation.optional next target) := by
  have sourceEffects := (DemandSound.valid sourceRow instruction sourceDemand).checked
  have ordinary (ran : Symbolic.pairedOrdinary instruction next values = some result) :=
    ordinary_row sourceRow targetRow nextDemand instruction next values result _ _ frame source target sourceBase targetFrame nowrap
      meaning sourceDemand targetDemand sourceData targetData sourceLinks targetLinks sourcePure targetPure ran
  cases instruction with
  | branch link offset =>
    cases link with
    | false =>
      have unchanged := JointControl.unchanged index sourceRow.out _ next values result (.branch offset) checked
      subst result
      exact control_row sourceRow targetRow nextDemand _ next values _ _ frame source target meaning sourceEffects targetDemand
        (.branch offset) (noncall_list next form)
    | true =>
      obtain ⟨targetOffset,rfl⟩ := call_form offset next form
      change (if Symbolic.branchCheck index (.branch true offset) (some (.branch true targetOffset)) values then
        some ⟨Symbolic.update values.source 30 (Symbolic.atom 8 index 0),Symbolic.update values.target 30 (Symbolic.atom 9 index 0)⟩
        else none) = some result at checked
      split at checked
      · cases checked
        exact call_row sourceRow targetRow nextDemand values index _ _ frame source target offset targetOffset stable meaning sourceEffects targetDemand
      · contradiction
  | branchCond condition offset =>
    have unchanged := JointControl.unchanged index sourceRow.out _ next values result (.condition condition offset) checked
    subst result
    exact control_row sourceRow targetRow nextDemand _ next values _ _ frame source target meaning sourceEffects targetDemand
      (.condition condition offset) (noncall_list next form)
  | compareBranch width nonzero rt offset =>
    have unchanged := JointControl.unchanged index sourceRow.out _ next values result (.compare width nonzero rt offset) checked
    subst result
    have controls : next.toList.all noncallCheck = true := by
      simp only [formCheck,Bool.and_eq_true] at form
      exact form.2
    exact control_row sourceRow targetRow nextDemand _ next values _ _ frame source target meaning sourceEffects targetDemand
      (.compare width nonzero rt offset) (noncall_list next controls)
  | testBranch nonzero rt bit offset =>
    have unchanged := JointControl.unchanged index sourceRow.out _ next values result (.test nonzero rt bit offset) checked
    subst result
    have controls : next.toList.all noncallCheck = true := by
      simp only [formCheck,Bool.and_eq_true] at form
      exact form.2
    exact control_row sourceRow targetRow nextDemand _ next values _ _ frame source target meaning sourceEffects targetDemand
      (.test nonzero rt bit offset) (noncall_list next controls)
  | branchReg rn ret =>
    have form : decide (rn = 30 ∧ ret = true) = true ∧ next.toList.all noncallCheck = true := by
      simpa only [formCheck,Bool.and_eq_true] using form
    obtain ⟨rfl,rfl⟩ := of_decide_eq_true form.1
    have unchanged := JointControl.unchanged index sourceRow.out _ next values result .returned checked
    subst result
    exact control_row sourceRow targetRow nextDemand _ next values _ _ frame source target meaning sourceEffects targetDemand
      .returned (noncall_list next form.2)
  | adr page rt offset =>
    cases page with
    | true => exact ordinary checked
    | false =>
      exact pool_adr_row sourceRow targetRow nextDemand values result index codeBase targetBase frame source target rt offset next
        meaning sourceEffects targetDemand sourcePC targetPC checked
  | memory load size rt rn address =>
    cases address with
    | pre offset => exact ordinary checked
    | post offset => exact ordinary checked
    | reg input extend amount => exact ordinary checked
    | offset offset =>
      by_cases direct : rn = 6
      · subst rn
        exact ordinary checked
      · have physical : rt.toNat < 31 ∧ rn.toNat < 31 ∧ rt.toNat ≠ 30 ∧ size ≠ .q := by
          simpa only [formCheck,if_neg direct,decide_eq_true_eq] using form
        let destination : Fin 31 := ⟨rt.toNat,physical.1⟩
        let base : Fin 31 := ⟨rn.toNat,physical.2.1⟩
        have rtEq : rt = Recipe.reg destination := SPromote.PrivateForm.register rt physical.1
        have rnEq : rn = Recipe.reg base := SPromote.PrivateForm.register rn physical.2.1
        have nonframe : base.val ≠ 6 := by
          intro same
          exact direct (BitVec.eq_of_toNat_eq same)
        rw [rtEq,rnEq] at sourceEffects checked reads ⊢
        apply unknown_row sourceRow targetRow nextDemand values result index _ _ frame source target load size destination base offset
          nonframe physical.2.2.1 physical.2.2.2 stable meaning sourceEffects next targetDemand ?_ checked
        intro nextEq isLoad member
        subst load
        exact reads size destination base offset nonframe rfl nextEq member
  | _ => exact ordinary checked

#print axioms pool_adr_row
#print axioms symbolic_row
end SClean.Split.Memory.Cleanup
