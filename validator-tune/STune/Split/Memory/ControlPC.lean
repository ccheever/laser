import STune.Split.Memory.ControlCases
import STune.Split.Memory.Targets
import STune.Split.Memory.PC

/-!
[inferred] Shared interpreted guards select the same actual branch arm. Calls
enter the actual callee; initialized return origins select real continuations.
-- @ref LLP 0002.003#34-producers — establish local control facts solely to carry memory equality.
-/
namespace STune.Split.Memory.ControlPC
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions SClean.Interpretation
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem ordinary_source (word : Instr) (form : Metadata.sourceForm word = true) :
    ∀ nonzero r offset, word = .compareBranch .x64 nonzero r offset → r.toNat ≠ 30 := by
  intro nonzero r offset same
  rw [same] at form
  change decide (r.toNat < 31 ∧ r.toNat ≠ 30) = true at form
  exact (of_decide_eq_true form).2

theorem ordinary_target (word : Instr) (form : Metadata.targetForm word = true) :
    ∀ nonzero r offset, word = .compareBranch .x64 nonzero r offset → r.toNat ≠ 30 := by
  intro nonzero r offset same
  rw [same] at form
  change decide (r.toNat < 31 ∧ r.toNat ≠ 30) = true at form
  exact (of_decide_eq_true form).2

theorem predicate_equal (run : Run) (index : Nat) (bound : index < 6027) (source target : FragmentV1Machine.State)
    (values result : Symbolic.Pair) (allowed : ControlData.conditional (Certificate.source index) = true)
    (forms : Metadata.forms index = true)
    (leftForm : Metadata.guardForm (Certificate.source index) values.source = true)
    (rightForms : (Certificate.selected index).toList.all (fun word => Metadata.guardForm word values.target) = true)
    (checked : Symbolic.step index values = some result)
    (meaning : Boundary.Meaning run.a.frames run.a.imageBase values source.machine target.machine)
    (other : Instr) (selected : Certificate.selected index = some other) :
    ControlData.predicate (Certificate.source index) source.machine = ControlData.predicate other target.machine := by
  obtain ⟨candidate,found,targetAllowed⟩ := ControlCases.conditional_target index bound allowed
  have same := Option.some.inj (selected.symm.trans found)
  subst candidate
  obtain ⟨word,guard,chosen,leftChecked,rightChecked,_⟩ := ControlData.conditional_step index values result allowed checked
  have same := Option.some.inj (selected.symm.trans chosen)
  subst word
  have targetForm := Targets.target index bound (by
    intro load size rt rn mode sourceShape
    rw [sourceShape] at allowed
    contradiction) other (by simp only [selected,Option.toList_some,List.mem_singleton])
  have rightForm := List.all_eq_true.mp rightForms other (by simp only [selected,Option.toList_some,List.mem_singleton])
  obtain ⟨env,base,l,r⟩ := meaning
  exact (ControlData.guard_value values.source env run.a.frames source.machine l _ allowed
    (ordinary_source _ (MetadataSound.source index forms)) leftForm guard leftChecked).symm.trans
    (ControlData.guard_value values.target env run.a.frames target.machine r other targetAllowed
      (ordinary_target other targetForm) rightForm guard rightChecked)

theorem relative_member (base : Addr) (index next : Nat) (nextBound : next < 6027) (offset : Addr)
    (actual : (base+BitVec.ofNat 64 (4*index))+offset = base+BitVec.ofNat 64 (4*next)) :
    next = (BitVec.ofNat 64 (4*index)+offset).toNat/4 := by
  rw [PC.offset_coordinate base index next nextBound offset actual]
  omega

theorem branch (run : Run) (index next : Nat) (bound : index < 6027) (nextBound : next < 6027)
    (source target : FragmentV1Machine.State) (pair : Machine run index source target) (called : Bool) (offset : Addr)
    (shape : Certificate.source index = .branch called offset)
    (actual : (Word.exec (Certificate.source index) source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*next)) :
    (nextState (Certificate.selected index) target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point next) ∧
    next ∈ (ScalarReplay.site index).next := by
  have selected := ControlShape.branch index bound called offset shape
  have sourceStep : (Arm64.exec (.branch called offset) source.machine).pc = source.machine.pc+offset := by cases called <;> rfl
  rw [shape] at actual
  change (Arm64.exec (.branch called offset) source.machine).pc = _ at actual
  rw [sourceStep,pair.sourcePC] at actual
  have mapped := PC.relative run.a.imageBase index next nextBound offset actual
  refine ⟨?_,?_⟩
  · rw [selected]
    change (Arm64.exec (.branch called _) target.machine).pc = _
    have targetStep : (Arm64.exec (.branch called (Certificate.displacement index offset)) target.machine).pc = target.machine.pc+Certificate.displacement index offset := by cases called <;> rfl
    rw [targetStep,pair.targetPC]
    exact mapped
  · have coordinate := relative_member run.a.imageBase index next nextBound offset actual
    rw [Edges.checked index bound,shape]
    cases called <;> simp only [Edges.successors,Checker.next,List.mem_singleton]
    all_goals exact coordinate

theorem conditional_coordinates (run : Run) (index next : Nat) (bound : index < 6027) (nextBound : next < 6027)
    (source target : FragmentV1Machine.State) (pair : Machine run index source target)
    (left right : Arm64.State) (choice : Bool) (offset : Addr) (kept : Certificate.kept index = true)
    (sourceStep : left.pc = if choice then source.machine.pc+offset else source.machine.pc+4)
    (targetStep : right.pc = if choice then target.machine.pc+Certificate.displacement index offset else target.machine.pc+4)
    (actual : left.pc = run.a.imageBase+BitVec.ofNat 64 (4*next)) :
    right.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point next) ∧
    (next = index+1 ∨ next = (BitVec.ofNat 64 (4*index)+offset).toNat/4) := by
  cases choice with
  | true =>
    simp only [↓reduceIte] at sourceStep targetStep
    have absolute : (run.a.imageBase+BitVec.ofNat 64 (4*index))+offset = run.a.imageBase+BitVec.ofNat 64 (4*next) := by
      rw [←pair.sourcePC,←sourceStep]
      exact actual
    exact ⟨by rw [targetStep,pair.targetPC]; exact PC.relative run.a.imageBase index next nextBound offset absolute,
      Or.inr (relative_member run.a.imageBase index next nextBound offset absolute)⟩
  | false =>
    simp only [Bool.false_eq_true,↓reduceIte] at sourceStep targetStep
    have targetNext : right.pc = target.machine.pc+(if Certificate.kept index then 4 else 0) := by rw [kept]; exact targetStep
    obtain ⟨same,mapped⟩ := PC.sequential run.a.imageBase index next bound nextBound source.machine target.machine left right
      pair.sourcePC pair.targetPC sourceStep targetNext actual
    exact ⟨mapped,Or.inl same⟩

theorem conditional_finish (run : Run) (index next : Nat) (bound : index < 6027) (nextBound : next < 6027)
    (source target : FragmentV1Machine.State) (pair : Machine run index source target)
    (other : Instr) (offset : Addr) (selected : Certificate.selected index = some other)
    (equal : ControlData.predicate (Certificate.source index) source.machine = ControlData.predicate other target.machine)
    (sourceStep : (Arm64.exec (Certificate.source index) source.machine).pc =
      if ControlData.predicate (Certificate.source index) source.machine then source.machine.pc+offset else source.machine.pc+4)
    (targetStep : (Arm64.exec other target.machine).pc =
      if ControlData.predicate other target.machine then target.machine.pc+Certificate.displacement index offset else target.machine.pc+4)
    (edges : (ScalarReplay.site index).next = [index+1,(BitVec.ofNat 64 (4*index)+offset).toNat/4])
    (actual : (Word.exec (Certificate.source index) source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*next)) :
    (nextState (Certificate.selected index) target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point next) ∧
    next ∈ (ScalarReplay.site index).next := by
  rw [←equal] at targetStep
  obtain ⟨mapped,member⟩ := conditional_coordinates run index next bound nextBound source target pair
    (Arm64.exec (Certificate.source index) source.machine) (Arm64.exec other target.machine)
    (ControlData.predicate (Certificate.source index) source.machine) offset (ControlShape.kept index other selected) sourceStep targetStep actual
  refine ⟨by rw [selected]; exact mapped,?_⟩
  rw [edges]
  simpa only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] using member

theorem conditional (run : Run) (index next : Nat) (bound : index < 6027) (nextBound : next < 6027)
    (source target : FragmentV1Machine.State) (pair : Machine run index source target)
    (values result : Symbolic.Pair) (allowed : ControlData.conditional (Certificate.source index) = true)
    (forms : Metadata.forms index = true)
    (leftForm : Metadata.guardForm (Certificate.source index) values.source = true)
    (rightForms : (Certificate.selected index).toList.all (fun word => Metadata.guardForm word values.target) = true)
    (checked : Symbolic.step index values = some result)
    (meaning : Boundary.Meaning run.a.frames run.a.imageBase values source.machine target.machine)
    (actual : (Word.exec (Certificate.source index) source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*next)) :
    (nextState (Certificate.selected index) target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point next) ∧
    next ∈ (ScalarReplay.site index).next := by
  have predicates := predicate_equal run index bound source target values result allowed forms leftForm rightForms checked meaning
  cases shape : Certificate.source index <;> simp only [shape,ControlData.conditional] at allowed <;> try contradiction
  case branchCond condition offset =>
    have selected := ControlShape.condition index bound condition offset shape
    apply conditional_finish run index next bound nextBound source target pair _ offset selected (predicates _ selected)
    · rw [shape]; rfl
    · rfl
    · rw [Edges.checked index bound,shape]; rfl
    · exact actual
  case compareBranch width nonzero register offset =>
    cases width with
    | w32 => contradiction
    | x64 =>
      rcases ControlShape.compare index bound nonzero register offset shape with registers | flags
      · obtain ⟨other,selected⟩ := registers
        apply conditional_finish run index next bound nextBound source target pair _ offset selected (predicates _ selected)
        · rw [shape]; rfl
        · rfl
        · rw [Edges.checked index bound,shape]; rfl
        · exact actual
      · obtain ⟨condition,selected⟩ := flags
        apply conditional_finish run index next bound nextBound source target pair _ offset selected (predicates _ selected)
        · rw [shape]; rfl
        · rfl
        · rw [Edges.checked index bound,shape]; rfl
        · exact actual

theorem returned (run : Run) (index next : Nat) (bound : index < 6027) (nextBound : next < 6027)
    (source target : FragmentV1Machine.State) (pair : Machine run index source target)
    (shape : Certificate.source index = .branchReg 30 true)
    (actual : (Word.exec (Certificate.source index) source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*next)) :
    (nextState (Certificate.selected index) target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point next) ∧
    next ∈ (ScalarReplay.site index).next := by
  have selected := ControlShape.returned index bound shape
  rw [shape] at actual
  change source.machine.x 30 = _ at actual
  refine ⟨?_,PC.return_member run source target index next bound nextBound shape pair.links actual⟩
  rw [selected]
  change target.machine.x 30 = _
  rw [pair.links.link.1,actual,Links.code_address run next (by omega)]

end STune.Split.Memory.ControlPC
