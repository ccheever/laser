import SClean.Split.Control.Routes
import SClean.Split.Control.OrdinaryOrigins
import Validator.Lower.FragmentV1.Fallthrough

/-!
[inferred] Sequential source words advance their real source PC, while the
target advances or stutters according to the checked shrinking map.
-- @ref LLP 0002.003#34-producers — compose ordinary instruction PCs with zero-step target deletion.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem ordinary_sequential (instruction : Arm64.Instr) (values next : Nat → Expressions.Term)
    (checked : Symbolic.ordinary instruction values = some next) : Recipe.sequential instruction = true := by
  unfold Symbolic.ordinary at checked
  split at checked
  · rfl
  · have supported := scalar_supported instruction values next checked
    cases instruction <;> simp only [SPromote.PureSound.supported] at supported <;> first | contradiction | rfl

theorem sequential_successors (row : Demand.Row) (instruction : Arm64.Instr)
    (sequential : Recipe.sequential instruction = true) :
    Demand.successors row instruction = [(row.context,row.index+1)] := by
  cases instruction <;> simp only [Recipe.sequential] at sequential <;> first | contradiction | rfl

theorem sequential_route (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (row : Demand.Row) (index : Nat) (bound : index < 8985)
    (pc : PCs run index sources target) (rowIndex : row.index = index)
    (instruction : Arm64.Instr) (source : Position.source index = instruction)
    (valid : DemandSound.Valid row instruction)
    (sourceSequential : Recipe.sequential instruction = true)
    (targetSequential : ∀ candidate ∈ (selected index).toList, Recipe.sequential candidate = true) :
    Routed run row (fun placement => Word.exec instruction (sources placement)) (optional (selected index) target) := by
  refine ⟨(row.context,index+1),?_,?_,?_⟩
  · apply checked_successor row instruction valid
    rw [sequential_successors row instruction sourceSequential,rowIndex]
    exact List.mem_singleton_self _
  · intro placement
    change (Arm64.exec instruction (sources placement).machine).pc = _
    rw [Recipe.sequential_pc instruction _ sourceSequential,pc.1 placement]
    exact MappedControl.source_next _ index
  · by_cases kept : Position.kept index = true
    · have selectedEq : selected index = some (Position.target (Position.point index)) := by
        simp only [selected,kept,↓reduceIte]
      rw [selectedEq]
      change (Arm64.exec (Position.target (Position.point index)) target.machine).pc = _
      rw [Recipe.sequential_pc _ target.machine (targetSequential _ (by rw [selectedEq]; exact List.mem_singleton_self _)),pc.2]
      exact ControlExecution.sequential run.a.imageBase index bound kept
    · have removed := Bool.eq_false_iff.mpr kept
      have selectedEq : selected index = none := by simp only [selected,removed,Bool.false_eq_true,↓reduceIte]
      rw [selectedEq]
      change target.machine.pc = _
      rw [pc.2]
      exact ControlExecution.deleted run.a.imageBase index bound removed

#print axioms sequential_route
end SClean.Split.Control
