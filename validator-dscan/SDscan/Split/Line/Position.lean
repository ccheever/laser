import SDscan.Split.Line.History

-- @ref LLP 0002.003#34-producers — recover concrete source indices and keep the external return outside the image.
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem image_nowrap (run : Run 3) : run.a.imageBase.toNat+24420 ≤ 2^64 := by
  have extent := run.entry.extent
  have count : (after 3).words.length = 6105 := word_count 4
  have nowrap := run.entry.noWrap
  rw [extent,count] at nowrap
  exact nowrap

def sourceIndex (run : Run 3) (state : FragmentV1Machine.State) : Nat :=
  (state.machine.pc.toNat-run.a.imageBase.toNat)/4

theorem source_index_pc (run : Run 3) (state : FragmentV1Machine.State) (index : Nat)
    (bound : index ≤ 4423) (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index)) :
    sourceIndex run state = index := by
  have nowrap := image_nowrap run
  have address := Lower.add_toNat run.a.imageBase (4*index) (by omega)
  unfold sourceIndex
  rw [pc,address]
  omega

theorem History.head {run trace instruction rest state}
    (history : History run trace (instruction::rest) state) :
    ∃ index, index < 4423 ∧ codeAt index = some instruction ∧
      state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index) := by
  obtain ⟨index,bound,actual,pc⟩ := source_head state instruction history.facts.runtime history.inCode.1 history.decoded.1
  have entry := history.facts.entry
  rw [entry] at pc
  exact ⟨index,bound,actual,pc⟩

theorem History.position {run trace instruction rest state}
    (history : History run trace (instruction::rest) state) :
    sourceIndex run state < 4423 ∧ codeAt (sourceIndex run state) = some instruction ∧
      state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*sourceIndex run state) := by
  obtain ⟨index,bound,actual,pc⟩ := history.head
  have same := source_index_pc run state index (by omega) pc
  rw [same]
  exact ⟨bound,actual,pc⟩

theorem host_outside (run : Run 3) :
    ¬ InsideImage (before 3).words run.a.imageBase (run.target.entry.machine.x 30) := by
  have host : run.target.entry.machine.x 30 = run.target.machine.x 30 := by rw [run.entry.canonical]; rfl
  rw [host]
  exact (Reference.artifact 3 run.a run.target run.entry).returnOutside

theorem host_not_index (run : Run 3) (index : Nat) (bound : index ≤ 4423) :
    run.target.entry.machine.x 30 ≠ run.a.imageBase+BitVec.ofNat 64 (4*index) := by
  intro same
  have nowrap := image_nowrap run
  have address := Lower.add_toNat run.a.imageBase (4*index) (by omega)
  apply host_outside run
  rw [same]
  change run.a.imageBase.toNat ≤ (run.a.imageBase+BitVec.ofNat 64 (4*index)).toNat ∧
    (run.a.imageBase+BitVec.ofNat 64 (4*index)).toNat < run.a.imageBase.toNat+4*(before 3).words.length
  have count : (before 3).words.length = 6105 := word_count 3
  rw [address,count]
  omega

#print axioms History.position
#print axioms host_not_index
end SDscan.Split.Line
