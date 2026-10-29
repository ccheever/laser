import STune.Split.Memory.Footprints
import STune.Split.Memory.SymbolicMemory
import STune.Split.Memory.ControlShape
import STune.Split.Memory.Targets
import STune.Split.Memory.Frames

/-!
[inferred] Interpret retained memory recipes using actual access provenance.
-- @ref LLP 0002.003#34-producers — ordinary load names require actual retained-byte equality.
-/
namespace STune.Split.Memory.MemoryCases
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem ordinary (run : Run) (head : List Instr) (word : Instr) (tail : List Instr)
    (split : run.instructions = head++word::tail) (index : Nat) (bound : index < 6027)
    (target : FragmentV1Machine.State) (pair : Machine run index (Trace.stateAt run head) target)
    (values result : Symbolic.Pair) (load : Bool) (size : Size) (rt rn : Reg) (offset : Addr)
    (source : Certificate.source index = .memory load size rt rn (.offset offset))
    (forms : Metadata.forms index = true) (stable : Metadata.loadStable index values = true)
    (step : Symbolic.step index values = some result) (notLink : rt.toNat ≠ 30)
    (meaning : Boundary.Meaning run.a.frames run.a.imageBase values (Trace.stateAt run head).machine target.machine) :
    Bytes.Related run.a (Word.exec (Certificate.source index) (Trace.stateAt run head)) (nextState (Certificate.selected index) target) ∧
    Links.Related run (Word.exec (Certificate.source index) (Trace.stateAt run head)) (nextState (Certificate.selected index) target) ∧
    Boundary.Meaning run.a.frames run.a.imageBase result
      (Arm64.exec (Certificate.source index) (Trace.stateAt run head).machine) (nextMachine (Certificate.selected index) target.machine) := by
  have sourceForm := MetadataSound.source index forms
  have sourceChecked := sourceForm
  rw [source] at sourceChecked
  obtain ⟨scalar,rtPhysical,rnPhysical,rnOrdinary,direct,indirect⟩ := MetadataSound.source_memory load size rt rn offset sourceChecked
  have retained := Targets.retained index bound load size rt rn (.offset offset) source
  obtain ⟨other,base,mode,selected,modePlain⟩ : ∃ other base mode,
      Certificate.selected index = some (.memory load size other base mode) ∧ plain mode := by
    rcases ControlShape.memory index bound load size rt rn offset source with deleted | kept
    · obtain ⟨candidate,actual⟩ := retained
      rw [deleted.1] at actual
      contradiction
    · exact kept
  have targetForm := Targets.target index bound (by
    intro l s r n m shape
    have same := Instr.memory.inj (source.symm.trans shape)
    have eq : rt = r := same.2.2.1
    simpa only [←eq] using notLink) (.memory load size other base mode) (by simp only [selected,Option.toList_some,List.mem_singleton])
  obtain ⟨_,otherPhysical,otherOrdinary,_,baseOrdinary,_,indexOrdinary⟩ := MetadataSound.target_memory load size other base mode targetForm
  obtain ⟨term,leftAddress,rightAddress,effect⟩ := SymbolicMemory.retained index values result load size rt rn other base offset mode source selected step
  have domain := Footprints.ordinary run head word tail split index bound pair.sourcePC load size rt rn offset source sourceForm pair.sourceBase notLink
  rw [source,selected]
  change Bytes.Related run.a (Word.exec _ _) (Word.exec _ _) ∧ Links.Related run (Word.exec _ _) (Word.exec _ _) ∧ _
  cases load with
  | false =>
    try dsimp only at effect
    rw [effect.2]
    exact MemoryStep.store run _ target values size rt rn other base offset mode term scalar modePlain notLink otherOrdinary
      rnOrdinary baseOrdinary indexOrdinary leftAddress rightAddress effect.1
      (fun byte inside => (domain byte inside).2) pair.bytes pair.links meaning
  | true =>
    try dsimp only at effect
    rw [effect]
    let destination : Fin 31 := ⟨rt.toNat,rtPhysical⟩
    let otherDestination : Fin 31 := ⟨other.toNat,otherPhysical⟩
    have rtEq := SPromote.PrivateForm.register rt rtPhysical
    have otherEq := SPromote.PrivateForm.register other otherPhysical
    have rtNot : rt ≠ 30 := fun same => notLink (congrArg BitVec.toNat same)
    unfold Metadata.loadStable at stable
    rw [source] at stable
    dsimp only at stable
    rw [if_neg rtNot] at stable
    simp only [Bool.and_eq_true] at stable
    have result := MemoryStep.load run (Trace.stateAt run head) target values index size destination otherDestination rn base offset mode term
      scalar modePlain notLink otherOrdinary rnOrdinary baseOrdinary indexOrdinary leftAddress rightAddress stable.1 stable.2 domain pair.bytes pair.links meaning
    change rt = Recipe.reg destination at rtEq
    change other = Recipe.reg otherDestination at otherEq
    simpa only [←rtEq,←otherEq,nextMachine] using result

end STune.Split.Memory.MemoryCases

namespace STune.Split.Memory.MemoryCases
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem saved (run : Run) (head : List Instr) (word : Instr) (tail : List Instr)
    (split : run.instructions = head++word::tail) (index : Nat) (bound : index < 6027)
    (target : FragmentV1Machine.State) (pair : Machine run index (Trace.stateAt run head) target)
    (values result : Symbolic.Pair) (load : Bool) (size : Size) (rt rn : Reg) (offset : Addr)
    (source : Certificate.source index = .memory load size rt rn (.offset offset))
    (forms : Metadata.forms index = true) (step : Symbolic.step index values = some result)
    (isLink : rt.toNat = 30)
    (meaning : Boundary.Meaning run.a.frames run.a.imageBase values (Trace.stateAt run head).machine target.machine) :
    Bytes.Related run.a (Word.exec (Certificate.source index) (Trace.stateAt run head)) (nextState (Certificate.selected index) target) ∧
    Links.Related run (Word.exec (Certificate.source index) (Trace.stateAt run head)) (nextState (Certificate.selected index) target) ∧
    Boundary.Meaning run.a.frames run.a.imageBase result
      (Arm64.exec (Certificate.source index) (Trace.stateAt run head).machine) (nextMachine (Certificate.selected index) target.machine) := by
  have sourceForm := MetadataSound.source index forms
  rw [source] at sourceForm
  obtain ⟨scalar,_,_,_,direct,indirect⟩ := MetadataSound.source_memory load size rt rn offset sourceForm
  have frame : rn = 6 := by
    by_cases same : rn = 6
    · exact same
    · exact False.elim (indirect same isLink)
  subst rn
  obtain ⟨rfl,alignment,extent,membership⟩ := direct rfl
  have rtEq : rt = 30 := BitVec.eq_of_toNat_eq isLink
  subst rt
  have selected : Certificate.selected index = some (.memory load .x 30 6 (.offset offset)) := by
    unfold Metadata.forms at forms
    rw [source] at forms
    change (_ && decide (Certificate.selected index = some (.memory load .x 30 6 (.offset offset)))) = true at forms
    simp only [Bool.and_eq_true,decide_eq_true_eq] at forms
    exact forms.2
  obtain ⟨_,_,_,effect⟩ := SymbolicMemory.retained index values result load .x 30 6 30 6 offset (.offset offset) source selected step
  let slot : Fin 3238 := ⟨offset.toNat/8,by omega⟩
  have scale : 8*slot.val = offset.toNat := by dsimp only [slot]; omega
  have offsetEq : offset = BitVec.ofNat 64 (8*slot.val) := by rw [scale,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have member : 8*slot.val ∈ SClean.Links.proposal.links := by rw [scale]; exact membership.mp (by decide)
  rw [source,selected]
  change Bytes.Related run.a (Word.exec _ _) (Word.exec _ _) ∧ Links.Related run (Word.exec _ _) (Word.exec _ _) ∧ _
  cases load with
  | false =>
    try dsimp only at effect
    rw [effect.2]
    refine ⟨?_,?_,?_⟩
    · rw [offsetEq]
      exact Bytes.saved_store run _ target slot member pair.sourceBase pair.targetBase pair.bytes
    · rw [offsetEq]
      exact Links.save run _ target slot pair.sourceBase pair.targetBase pair.links
    · obtain ⟨env,base,left,right⟩ := meaning
      exact ⟨env,base,ScalarMeaning.store values.source env run.a.frames _ left .x 30 6 (.offset offset) (by decide) trivial,
        ScalarMeaning.store values.target env run.a.frames _ right .x 30 6 (.offset offset) (by decide) trivial⟩
  | true =>
    try dsimp only at effect
    rw [effect]
    have targetEmpty : ∀ candidate ∈ (some (.memory true .x 30 6 (.offset offset)) : Option Instr).toList,
        Arm64.Conformance.stores candidate target.machine = [] := by
      intro candidate present
      have same : candidate = .memory true .x 30 6 (.offset offset) := by simpa using present
      rw [same]
      rfl
    refine ⟨Frames.bytes run _ target _ (some _) pair.bytes rfl targetEmpty,?_,?_⟩
    · have actual := (Trace.instruction run head word tail split index bound pair.sourcePC).trans source
      have safe := Trace.safe run head word tail split
      rw [actual] at safe
      have access := safe ⟨true,(Trace.stateAt run head).machine.x 6+offset,8⟩ (by simp [Lower.accesses,Arm64.address,Arm64.State.readX,Size.bytes])
      obtain ⟨_,region,_,_,_,_,initialized⟩ := access
      have first := initialized 0 (by change 0 < 8; decide)
      have init : (Trace.stateAt run head).initialized (run.a.frames+BitVec.ofNat 64 (8*slot.val)) = true := by
        simpa only [pair.sourceBase,offsetEq,BitVec.ofNat_eq_ofNat,BitVec.add_zero] using first
      rw [offsetEq]
      exact Links.restore run _ target slot pair.sourceBase pair.targetBase member init pair.links
    · obtain ⟨env,base,left,right⟩ := meaning
      exact ⟨env,base,ScalarMeaning.load_link values.source env run.a.frames _ left .x 6 (.offset offset) (by decide) trivial _,
        ScalarMeaning.load_link values.target env run.a.frames _ right .x 6 (.offset offset) (by decide) trivial _⟩

end STune.Split.Memory.MemoryCases
