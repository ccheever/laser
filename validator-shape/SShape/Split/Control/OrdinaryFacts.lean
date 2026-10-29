import SShape.Split.Control.Coordinate
import SShape.Split.Control.Demand

/-! [inferred] Ordinary steps use their exact source effects and real edges.
The macro-entry exclusion follows from the checked positive macro intervals.
-- @ref LLP 0002.003#34-producers — keep ordinary and whole-macro adapters explicit.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem macro_intervals : proposal.macros.toList.all (fun m => decide (m.start < m.stop)) = true := by decide +kernel

 theorem macro_entry_absent (index : Nat) (absent : macroAt index = none) : macroEntry index = none := by
  apply Array.find?_eq_none.mpr
  intro m member hit
  have first : m.start = index := by simpa only [beq_iff_eq] using hit
  have positive : m.start < m.stop := of_decide_eq_true (List.all_eq_true.mp macro_intervals m (by simpa using member))
  have none := Array.find?_eq_none.mp absent m member
  apply none
  simp only [decide_eq_true_eq]
  omega

 theorem ordinary_exclusions (index : Nat) (normal : ordinary index = true) :
    index ≠ 76 ∧ index ≠ 80 ∧ index ≠ 88 ∧ macroEntry index = none := by
  have parts := ordinary_parts index normal
  exact ⟨by omega,by omega,by omega,macro_entry_absent index parts.2⟩

 theorem ordinary_coordinate (index : Nat) (normal : ordinary index = true) : coordinate index = point index := by
  have excluded := ordinary_exclusions index normal
  simp only [coordinate,excluded.2.1,excluded.2.2.1,↓reduceIte]

 theorem Normal.target_point {run index source target} (normal : Normal run index source target)
    (ordinary : ordinary index = true) : target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*point index) := by
  have pc := normal.targetPC
  rw [ordinary_coordinate index ordinary] at pc
  exact pc

 theorem ordinary_effects (index : Nat) (normal : ordinary index = true) :
    actualEffects index = match Certificate.source index with
      | .branch true _ => ([],[30])
      | instruction => (STune.Checker.effects instruction).getD ([],[]) := by
  have excluded := ordinary_exclusions index normal
  simp only [actualEffects,excluded.1,excluded.2.1,excluded.2.2.1,excluded.2.2.2,↓reduceIte]
  rfl

 theorem ordinary_next (index : Nat) (normal : ordinary index = true) :
    realNext liveData.calls index = match Certificate.source index with
      | .branch true off => [(BitVec.ofNat 64 (4*index)+off).toNat/4]
      | .branchReg .. => liveData.calls.map (·+1)
      | instruction => Checker.next index instruction := by
  have excluded := ordinary_exclusions index normal
  simp only [realNext,excluded.1,excluded.2.1,excluded.2.2.1,excluded.2.2.2,↓reduceIte]
  rfl

 theorem source_singleton (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run index source target) :
    Word.Located STune.tunedImage [Certificate.source index] source := by
  have within : index < STune.tunedImage.intentions.length := by rw [STune.DecodeFacts.instruction_count]; exact normal.bound
  have lookup := Lookup.source index normal.bound
  rw [List.getElem?_eq_getElem within,Option.getD_some] at lookup
  refine ⟨⟨index,within,?_,?_⟩,trivial⟩
  · rw [List.getElem?_eq_getElem within,lookup]
  · rw [heap.sourceEntry]
    exact normal.sourcePC

 theorem ordinary_target_located (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run source target) (normal : Normal run index source target) (ordinary : ordinary index = true) :
    Word.Located shapedImage [Certificate.target (point index)] target := by
  have facts := ordinary_facts index normal.bound ordinary
  apply target_singleton (point index) facts.2.1 target
  have base : target.entry.input.imageBase = run.a.imageBase := by rw [heap.targetEntry,run.entry.canonical]; rfl
  rw [base]
  exact normal.target_point ordinary

end SShape.Split.Control
