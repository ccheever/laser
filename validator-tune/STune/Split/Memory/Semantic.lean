import STune.Split.Memory.MemoryCases
import STune.Split.Memory.ADR
import STune.Split.Memory.Internal
import STune.Split.Memory.ControlPC
import STune.Split.Memory.Classification

/-!
[inferred] The joint local step proves the requested memory projection while
also retaining enough scalar/control interpretation to justify the next read.
-- @ref LLP 0002.003#34-producers — compose independent actual execution rules for every accepted recipe.
-/
namespace STune.Split.Memory.Semantic
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions SClean.Interpretation
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem data (run : Run) (head : List Instr) (word : Instr) (tail : List Instr)
    (split : run.instructions = head++word::tail) (index : Nat) (bound : index < 6027)
    (target : FragmentV1Machine.State) (pair : Machine run index (Trace.stateAt run head) target)
    (values result : Symbolic.Pair) (forms : Metadata.forms index = true)
    (stable : Metadata.loadStable index values = true) (step : Symbolic.step index values = some result)
    (meaning : Boundary.Meaning run.a.frames run.a.imageBase values (Trace.stateAt run head).machine target.machine) :
    Bytes.Related run.a (Word.exec (Certificate.source index) (Trace.stateAt run head)) (nextState (Certificate.selected index) target) ∧
    Links.Related run (Word.exec (Certificate.source index) (Trace.stateAt run head)) (nextState (Certificate.selected index) target) ∧
    Boundary.Meaning run.a.frames run.a.imageBase result
      (Arm64.exec (Certificate.source index) (Trace.stateAt run head).machine) (nextMachine (Certificate.selected index) target.machine) := by
  have sourceForm := MetadataSound.source index forms
  by_cases pure : SPromote.PureSound.supported (Certificate.source index) = true
  · obtain ⟨left,right⟩ := ScalarStep.forms index pure forms
    have machineEq : (nextState (Certificate.selected index) target).machine = nextMachine (Certificate.selected index) target.machine := by
      cases Certificate.selected index <;> rfl
    simpa only [machineEq] using ScalarStep.semantic run index _ target values result left right step pair.bytes pair.links meaning
  · rcases Classification.source _ sourceForm pure with memory | adr | branch | condition | compare | returned
    · obtain ⟨load,size,rt,rn,offset,shape⟩ := memory
      by_cases saved : rt.toNat = 30
      · exact MemoryCases.saved run head word tail split index bound target pair values result load size rt rn offset shape forms step saved meaning
      · exact MemoryCases.ordinary run head word tail split index bound target pair values result load size rt rn offset shape forms stable step saved meaning
    · obtain ⟨rd,offset,shape⟩ := adr
      obtain ⟨dest,selected⟩ : ∃ dest, Certificate.selected index = some (.adr false dest (Certificate.displacement index offset)) := by
        rcases ControlShape.adr index bound rd offset shape with deleted | retained
        · obtain ⟨candidate,present⟩ := Internal.adr_retained index bound false rd offset shape
          rw [deleted] at present
          contradiction
        · exact retained
      have targetForm := Targets.target index bound (by
        intro load size rt rn mode same
        rw [shape] at same
        contradiction) (.adr false dest (Certificate.displacement index offset)) (by simp only [selected,Option.toList_some,List.mem_singleton])
      rw [shape] at sourceForm
      exact ADR.semantic run index _ target pair values result rd dest offset shape selected sourceForm targetForm step meaning
    · obtain ⟨called,offset,shape⟩ := branch
      exact ControlCases.branch run index bound _ target pair values result called offset shape step meaning
    · obtain ⟨condition,offset,shape⟩ := condition
      exact ControlCases.conditional run index bound _ target values result (by rw [shape]; rfl) step pair.bytes pair.links meaning
    · obtain ⟨nonzero,rt,offset,shape⟩ := compare
      exact ControlCases.conditional run index bound _ target values result (by rw [shape]; rfl) step pair.bytes pair.links meaning
    · exact ControlCases.returned run index bound _ target values result returned step pair.bytes pair.links meaning

theorem pure_internal (word : Instr) (supported : SPromote.PureSound.supported word = true) : Checker.internal word = true := by
  cases word <;> simp only [SPromote.PureSound.supported] at supported <;> first | contradiction | rfl

theorem next (run : Run) (index next : Nat) (bound : index < 6027) (nextBound : next < 6027)
    (source target : FragmentV1Machine.State) (pair : Machine run index source target)
    (values result : Symbolic.Pair) (forms : Metadata.forms index = true)
    (leftForm : Metadata.guardForm (Certificate.source index) values.source = true)
    (rightForms : (Certificate.selected index).toList.all (fun word => Metadata.guardForm word values.target) = true)
    (step : Symbolic.step index values = some result)
    (meaning : Boundary.Meaning run.a.frames run.a.imageBase values source.machine target.machine)
    (actual : (Word.exec (Certificate.source index) source).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*next)) :
    (nextState (Certificate.selected index) target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point next) ∧
    next ∈ (ScalarReplay.site index).next := by
  by_cases internal : Checker.internal (Certificate.source index) = true
  · exact (Internal.next run index next source target bound nextBound pair internal actual).2
  · have sourceForm := MetadataSound.source index forms
    by_cases pure : SPromote.PureSound.supported (Certificate.source index) = true
    · exact False.elim (internal (pure_internal _ pure))
    · rcases Classification.source _ sourceForm pure with memory | adr | branch | condition | compare | returned
      · obtain ⟨load,size,rt,rn,offset,shape⟩ := memory
        exact False.elim (internal (by rw [shape]; rfl))
      · obtain ⟨rd,offset,shape⟩ := adr
        exact False.elim (internal (by rw [shape]; rfl))
      · obtain ⟨called,offset,shape⟩ := branch
        exact ControlPC.branch run index next bound nextBound source target pair called offset shape actual
      · obtain ⟨condition,offset,shape⟩ := condition
        exact ControlPC.conditional run index next bound nextBound source target pair values result (by rw [shape]; rfl)
          forms leftForm rightForms step meaning actual
      · obtain ⟨nonzero,rt,offset,shape⟩ := compare
        exact ControlPC.conditional run index next bound nextBound source target pair values result (by rw [shape]; rfl)
          forms leftForm rightForms step meaning actual
      · exact ControlPC.returned run index next bound nextBound source target pair returned actual

#print axioms data
#print axioms next
end STune.Split.Memory.Semantic
