import SDscan.Split.Line.Empty.Data

/-! [inferred] On the root startup/exit corridor every data load is a direct
frame load. Full register agreement avoids any saved-return CFG premise.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — replay an actual unchanged corridor using its exact loaded byte domain.
-/
namespace SDscan.Split.Line.Empty
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

structure Strong (run : Run 3) (source target : FragmentV1Machine.State) : Prop where
  heap : Heap run source target
  data : Agree allKeys source.machine target.machine
  pc : source.machine.pc = target.machine.pc
  runtime : SClean.ExecutablePath.Runtime lexerS3 (after 3) target

theorem Strong.boundary {run source target} (related : Strong run source target) (index : Nat) :
    Boundary run index source target := by
  refine ⟨related.heap,⟨?_,?_,?_⟩,related.pc,related.runtime⟩
  · intro r _
    exact related.data.1 r (List.mem_range.mpr (by have := r.isLt; omega))
  · intro _
    exact related.data.2.1 (List.mem_range.mpr (by decide))
  · intro r _
    exact related.data.2.2 r (List.mem_range.mpr (by have := r.isLt; omega))

theorem initial_strong (run : Run 3) : Strong run (Reference.state 3 run.a run.target) run.target :=
  ⟨initial_heap run,⟨fun _ _ => rfl,fun _ => rfl,fun _ _ => rfl⟩,rfl,target_initial_runtime run⟩

theorem corridor_domain (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (source : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (inside : corridor (sourceIndex run source)) : ReadDomain run instruction source.machine := by
  intro size rt rn mode actual
  have current := history.position
  have cert := (corridor_facts _ inside instruction current.2.1).1
  rw [actual] at cert
  have baseReg : rn = 6 := of_decide_eq_true cert
  subst rn
  exact frame_read_domain run source history.facts.base size rt mode
    (by rw [←actual]; exact source_frame_class _ current.1 instruction current.2.1)

theorem step (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (source target : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (inside : corridor (sourceIndex run source)) (related : Strong run source target) :
    Word.Decodes [instruction] target ∧ Word.Safe [instruction] target ∧
    Word.InCode (after 3).toArtifact [instruction] target ∧ ReservedInstruction instruction ∧
    Strong run (Word.exec instruction source) (Word.exec instruction target) := by
  have current := history.position
  have classified := source_context _ current.1 instruction current.2.1
  have form := context_form instruction classified.2
  have shape := context_data_shape instruction form
  have inputs := (corridor_facts _ inside instruction current.2.1).2.2.2
  have reserved := source_reserved _ current.1 instruction current.2.1
  have safe := context_safe instruction shape allKeys source target related.data related.heap.stack inputs
    related.heap.regions related.heap.ghosts history.safe.1
  have targetPosition : target.machine.pc = target.entry.input.imageBase+BitVec.ofNat 64 (4*sourceIndex run source) := by
    rw [←related.pc,related.heap.input]
    exact current.2.2
  have other : sourceIndex run source ≠ 76 := by rcases inside with left | right <;> omega
  have fetched := unchanged_decode target related.runtime.placed _ current.1 instruction current.2.1 other targetPosition
  have inCode := unchanged_codePC source.entry.input.imageBase source.machine.pc history.inCode.1
  rw [related.heap.base,related.pc] at inCode
  refine ⟨⟨fetched,trivial⟩,⟨safe,trivial⟩,⟨inCode,trivial⟩,reserved,?_,?_,?_,?_⟩
  · exact context_heap run instruction shape allKeys source target related.heap related.data inputs reserved
  · exact context_agree instruction form allKeys allKeys source.machine target.machine related.data related.pc
      related.heap.stack inputs (fun _ member _ => member)
      (context_read run instruction allKeys source target related.heap related.data inputs
        (corridor_domain run trace instruction rest source history inside))
  · exact context_pc instruction allKeys source.machine target.machine related.data related.pc related.heap.stack inputs
  · exact related.runtime.after instruction safe

#print axioms step
end SDscan.Split.Line.Empty
