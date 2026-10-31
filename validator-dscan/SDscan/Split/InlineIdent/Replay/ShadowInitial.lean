import SDscan.Split.InlineIdent.Replay.Initial

/-! [inferred] The source-image shadow starts from its actual supplied-completion snapshot.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — use the canonical predecessor overlay, not an invented initial target.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_reference_memory (run : Run 1) (bits : Nat) :
    ReplayMemory run.a bits (Reference.state 1 run.a run.target) run.target := by
  have ordinary : SPromote.MemoryFrame.EqualOn (SClean.MachineMemory.Ordinary run.a)
      (Reference.state 1 run.a run.target) run.target := by
    intro address member
    obtain ⟨region,found,inside⟩ := member
    exact ⟨Reference.preserve 1 run.a run.memory run.target run.contract run.entry region found address inside,
      by change entryInitialized lexerS3 run.a address = run.target.initialized address; rw [show run.target.initialized = entryInitialized lexerS3 run.a from run.machine.2.1]⟩
  have pools (byte : Nat) (bound : byte < 312) :
      (Reference.state 1 run.a run.target).machine.mem (run.a.imageBase+24108+BitVec.ofNat 64 byte) =
        run.target.machine.mem (run.a.imageBase+24108+BitVec.ofNat 64 byte) := by
    have first := replay_pool_placed 1 run.a.imageBase _ _ (original_entry run).placed
      (Reference.artifact 1 run.a run.target run.entry).placed byte bound
    exact first.symm.trans (replay_initial_pool run byte bound)
  refine ⟨?_,?_⟩
  · intro address member
    rcases member.1 with caller | ⟨byte,bound,rfl⟩
    · exact ordinary address caller
    · exact ⟨pools byte bound,by change entryInitialized lexerS3 run.a _ = run.target.initialized _; rw [show run.target.initialized = entryInitialized lexerS3 run.a from run.machine.2.1]⟩
  · intro offset member _ byte bound
    exact ordinary _ (replay_initial_home_ordinary run offset member byte bound)

theorem replay_shadow_initial_memory (run : Run 1) (bits : Nat) :
    ReplayMemory run.a bits (originalInitial run) (Reference.state 1 run.a run.target) := by
  have left := replay_initial_memory run bits
  have right := replay_reference_memory run bits
  refine ⟨?_,?_⟩
  · intro address member
    exact ⟨(left.retained address member).1.trans (right.retained address member).1.symm,
      (left.retained address member).2.trans (right.retained address member).2.symm⟩
  · intro offset member needed byte bound
    have first := left.homes offset member needed byte bound
    have second := right.homes offset member needed byte bound
    exact ⟨first.1.trans second.1.symm,first.2.trans second.2.symm⟩

theorem replay_shadow_initial_live (run : Run 1) (bits : Nat) :
    ReplayLive bits (originalInitial run).machine (Reference.state 1 run.a run.target).machine := by
  intro key _
  by_cases physical : key < 31
  · simp only [SShape.Split.Values.view,SPromote.WordView.view,physical,↓reduceDIte]
    rfl
  · by_cases flags : key = 32
    · subst key; rfl
    · simp only [SShape.Split.Values.view,SPromote.WordView.view,physical,flags,↓reduceDIte,Nat.not_lt_zero,and_false,ite_false]

theorem replay_shadow_initial_runtime (run : Run 1) :
    SClean.ExecutablePath.Runtime lexerS3 (before 1) (Reference.state 1 run.a run.target) :=
  SClean.ExecutablePath.Runtime.entry lexerS3 (before 1) run.a _
    (Reference.admitted 1 run.a run.memory run.target run.contract run.machine run.entry)
    (Reference.artifact 1 run.a run.target run.entry)

#print axioms replay_shadow_initial_memory
#print axioms replay_shadow_initial_runtime
end SDscan.Split.InlineIdent
