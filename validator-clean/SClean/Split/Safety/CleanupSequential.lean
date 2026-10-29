import SClean.Split.Safety.CleanupNode
import SClean.Split.Safety.CleanupOrdinarySafety

/-!
[inferred] Ordinary, private, indirect-memory and pool-ADR rows all advance
sequentially. Zero target steps follow the checked shrinking-map equality.
-- @ref LLP 0002.003#34-producers — align actual sequential successors with zero/one projected steps.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Position.target Position.point Position.kept Demand.proposal

theorem cleanup_optional_linear (instruction : Option Arm64.Instr) (values next : Nat → Expressions.Term)
    (checked : Symbolic.optional instruction values = some next) :
    ∀ candidate ∈ instruction.toList, Recipe.sequential candidate = true := by
  cases instruction with
  | none => intro _ member; contradiction
  | some candidate =>
    intro instruction member
    have same : instruction = candidate := List.mem_singleton.mp member
    subst instruction
    exact OrdinaryPC.ordinary candidate values next checked

theorem sequential_successors_raw (row : Demand.Row) (instruction : Arm64.Instr)
    (linear : Recipe.sequential instruction = true) :
    Demand.successors row instruction = [(row.context,row.index+1)] := by
  cases instruction <;> simp only [Recipe.sequential] at linear
  all_goals first | rfl | contradiction

theorem cleanup_sequential_successors (node : CleanupNode) (instruction : Arm64.Instr)
    (actual : Position.source node.index = instruction) (linear : Recipe.sequential instruction = true) :
    node.row.successors = [(node.context,node.index+1)] := by
  rw [node.valid.successors,actual,sequential_successors_raw node.row instruction linear,node.coordinates.1,node.coordinates.2]

theorem cleanup_sequential_pc (run : Run) (node : CleanupNode) (nextIndex : Nat)
    (source target : FragmentV1Machine.State) (control : CleanupControl run node.context node.index source target)
    (instruction : Arm64.Instr) (actual : Position.source node.index = instruction)
    (sourceLinear : Recipe.sequential instruction = true)
    (targetLinear : ∀ candidate ∈ (targetOption node.index).toList, Recipe.sequential candidate = true)
    (nextBound : nextIndex < 8985)
    (nextPC : (Word.exec instruction source).machine.pc = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex)) :
    nextIndex = node.index+1 ∧
      (execOptional (targetOption node.index) target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Position.point nextIndex) := by
  have nextSource : source.machine.pc+4 = BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*nextIndex) := by
    change (Arm64.exec instruction source.machine).pc = _ at nextPC
    rw [Recipe.sequential_pc _ _ sourceLinear] at nextPC
    exact nextPC
  have same := source_sequential_index _ source.machine node.index nextIndex node.codeBound nextBound control.sourcePC nextSource
  refine ⟨same,?_⟩
  rw [same]
  cases selected : targetOption node.index with
  | none =>
    have removed : Position.kept node.index = false := by
      have shape := targetOption_shape node.index
      rw [selected] at shape
      exact shape.symm
    exact control.targetPC.trans (ControlExecution.deleted run.a.imageBase node.index node.codeBound removed)
  | some candidate =>
    have chosen := target_option_some node.index candidate selected
    change (Arm64.exec candidate target.machine).pc = _
    rw [Recipe.sequential_pc candidate target.machine (targetLinear candidate (by rw [selected]; simp)),control.targetPC]
    exact ControlExecution.sequential run.a.imageBase node.index node.codeBound chosen.1

end SClean.Split.Safety
