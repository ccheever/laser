import SDscan.Split.InlineIdent.Replay.SourceNext

/-! [inferred] An admitted original execution supplies the initial replay boundary and each actual current instruction.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — no boundary is inferred solely from safe completion existence.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_replay_initial (old : SShape.Run) : OriginReplayBoundary old 0 old.target := by
  refine ⟨0,originInitial,by decide,origin_initial_node.1,origin_initial_shaped old,by decide +kernel,?_,?_⟩
  · rw [origin_initial_node.2.1]
    exact old.entry.pc
  · rw [origin_initial_node.2.2]
    intro call member
    contradiction

theorem origin_replay_current (old : SShape.Run) (head tail : List Instr) (instruction : Instr)
    (split : old.shaped = head++instruction::tail) (replay : Nat)
    (before : OriginReplayBoundary old replay (Word.execute head old.target)) :
    replay < 4669 ∧ (replayRow replay).index < 4359 ∧
    instruction = sourceInstruction (replayRow replay).index ∧
    (Word.execute head old.target).machine.pc = old.a.imageBase+BitVec.ofNat 64 (4*(replayRow replay).index) := by
  obtain ⟨number,facts,bound,atNode,holds,mapped,pc,contextBound⟩ := before
  have node := origin_node_facts number bound facts atNode
  have correspondence := origin_replay_facts number replay bound mapped
  have located := (SShape.Split.Control.proof old).1
  rw [split,Word.located_append] at located
  have entryBase : (Word.execute head old.target).entry.input.imageBase = old.a.imageBase := by
    rw [Word.execute_entry,old.entry.canonical]
    rfl
  have actual := origin_shaped_current old.a _ instruction entryBase (originRow number).index node.indexBound pc located.2.1
  refine ⟨correspondence.bound,by rw [correspondence.index]; exact node.indexBound,?_,?_⟩
  · rw [correspondence.index]
    exact actual
  · rw [correspondence.index]
    exact pc

#print axioms origin_replay_current
end SDscan.Split.InlineIdent
