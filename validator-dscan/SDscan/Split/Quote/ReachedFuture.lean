import SDscan.Split.Quote.SourceEdge

/-! [inferred] Any actual located source prefix is a prefix of the frozen
canonical completion; its remaining future supplies current load safety.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — recover safety from the same admitted source completion.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem reached_future (run : Run 2) (state : FragmentV1Machine.State) (reached : SourceReachable run state) :
    Nonempty (Future run state) := by
  obtain ⟨path⟩ := source_path run
  obtain ⟨future⟩ := initial_future run path
  obtain ⟨head,equal,_safe,located⟩ := reached
  obtain ⟨rest,_split⟩ := future.consume run (sourceInitial run) head located
  rw [equal]
  exact ⟨rest⟩

theorem reached_word_safe (run : Run 2) (state : FragmentV1Machine.State) (reached : SourceReachable run state)
    (i : Nat) (bound : i < 4359) (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) :
    Word.Safe [Dead.code i] state := by
  obtain ⟨future⟩ := reached_future run state reached
  have input : state.entry.input = run.a := by rw [future.entry run state]; rfl
  have atWord : SourceAt [i] state := by simpa [SourceAt,sourceWords,input] using And.intro pc True.intro
  have located : Word.Located sourceImage [Dead.code i] state := by
    change Word.Located sourceImage (sourceWords [i]) state
    apply source_at_located [i] state atWord
    intro j member
    have same : j = i := by simpa only [List.mem_singleton] using member
    exact same ▸ bound
  obtain ⟨_next,split⟩ := future.consume run state [Dead.code i] located
  have safe := future.safe
  rw [split,Word.safe_append] at safe
  exact safe.1

#print axioms reached_word_safe
end SDscan.Split.Quote
