import SDscan.Split.Line.ContextRead
import SDscan.Split.Line.ContextEffects
import SDscan.Split.Line.ContextFetch
import SDscan.Split.Line.ContextChecks
import SDscan.Split.Line.Position

/-! [inferred] One boundary relates actual source and target states. Every
unchanged step advances its safety, bytes, ghosts, PC and live data together.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — use one target path for all replay clauses.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

structure Boundary (run : Run 3) (index : Nat) (source target : FragmentV1Machine.State) : Prop where
  heap : Heap run source target
  data : Agree (live index) source.machine target.machine
  pc : source.machine.pc = target.machine.pc
  targetRuntime : SClean.ExecutablePath.Runtime lexerS3 (after 3) target

theorem target_initial_runtime (run : Run 3) :
    SClean.ExecutablePath.Runtime lexerS3 (after 3) run.target :=
  SClean.ExecutablePath.Runtime.entry lexerS3 (after 3) run.a run.target
    (SPromote.ContractMemory.machine run.a run.memory run.target run.contract run.machine) run.entry

theorem initial_boundary (run : Run 3) : Boundary run 0 (Reference.state 3 run.a run.target) run.target := by
  exact ⟨initial_heap run,⟨fun _ _ => rfl,fun _ => rfl,fun _ _ => rfl⟩,rfl,target_initial_runtime run⟩

theorem Heap.base {run : Run 3} {source target : FragmentV1Machine.State} (heap : Heap run source target) :
    source.entry.input.imageBase = target.entry.input.imageBase := by
  rw [heap.sourceEntry,heap.targetEntry,run.entry.canonical]
  rfl

theorem boundary_step (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (index next : Nat) (bound : index < 4423) (actual : codeAt index = some instruction)
    (other : index ≠ 76) (edge : next ∈ successors demandData.calls index instruction)
    (source target : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (related : Boundary run index source target)
    (position : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index))
    (domain : ReadDomain run instruction source.machine) :
    Word.Decodes [instruction] target ∧ Word.Safe [instruction] target ∧
    Word.InCode (after 3).toArtifact [instruction] target ∧ ReservedInstruction instruction ∧
    Boundary run next (Word.exec instruction source) (Word.exec instruction target) := by
  have classified := source_context index bound instruction actual
  have form := context_form instruction classified.2
  have shape := context_data_shape instruction form
  have inputs := demand_inputs index bound instruction actual
  have reserved := source_reserved index bound instruction actual
  have safe := context_safe instruction shape (live index) source target related.data related.heap.stack inputs
    related.heap.regions related.heap.ghosts history.safe.1
  have targetPosition : target.machine.pc = target.entry.input.imageBase+BitVec.ofNat 64 (4*index) := by
    rw [←related.pc,related.heap.input]
    exact position
  have fetched := unchanged_decode target related.targetRuntime.placed index bound instruction actual other targetPosition
  have inCode := unchanged_codePC source.entry.input.imageBase source.machine.pc history.inCode.1
  rw [related.heap.base,related.pc] at inCode
  refine ⟨⟨fetched,trivial⟩,⟨safe,trivial⟩,⟨inCode,trivial⟩,reserved,?_,?_,?_,?_⟩
  · exact context_heap run instruction shape (live index) source target related.heap related.data inputs reserved
  · exact context_live_agree run index next bound instruction actual edge form source target related.heap related.data related.pc domain
  · exact context_pc instruction (live index) source.machine target.machine related.data related.pc related.heap.stack inputs
  · exact related.targetRuntime.after instruction safe

#print axioms boundary_step
end SDscan.Split.Line
