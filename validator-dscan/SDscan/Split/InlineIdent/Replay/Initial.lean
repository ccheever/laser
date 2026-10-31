import SDscan.Split.InlineIdent.Original
import SDscan.Split.InlineIdent.Replay.Memory
import SDscan.Split.InlineIdent.Replay.Pure
import SDscan.Split.InlineIdent.Replay.Pool

/-! [inferred] The admitted target and its original shaped overlay start related.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialize replay from canonical admission, including private initialized ghosts.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_initial_initialized (run : Run 1) (address : Addr) :
    (originalInitial run).initialized address = run.target.initialized address := by
  change entryInitialized lexerS3 run.a address = run.target.initialized address
  rw [show run.target.initialized = entryInitialized lexerS3 run.a from run.machine.2.1]

theorem replay_initial_ordinary (run : Run 1) :
    SPromote.MemoryFrame.EqualOn (SClean.MachineMemory.Ordinary run.a) (originalInitial run) run.target := by
  have firstContract := Reference.admitted 1 run.a run.memory run.target run.contract run.machine run.entry
  have firstEntry := Reference.artifact 1 run.a run.target run.entry
  intro address member
  obtain ⟨region,found,inside⟩ := member
  exact ⟨(Reference.preserve 0 run.a _ (Reference.state 1 run.a run.target) firstContract firstEntry
      region found address inside).trans
      (Reference.preserve 1 run.a run.memory run.target run.contract run.entry region found address inside),
    replay_initial_initialized run address⟩

theorem replay_initial_pool (run : Run 1) (byte : Nat) (bound : byte < 312) :
    (originalInitial run).machine.mem (run.a.imageBase+24108+BitVec.ofNat 64 byte) =
      run.target.machine.mem (run.a.imageBase+24108+BitVec.ofNat 64 byte) := by
  exact replay_pool_placed 2 run.a.imageBase _ _ (original_entry run).placed run.entry.placed byte bound

theorem replay_initial_home_ordinary (run : Run 1) (offset : Nat) (member : offset ∈ replayData.homes)
    (byte : Nat) (bound : byte < 8) :
    SClean.MachineMemory.Ordinary run.a (run.a.frames+BitVec.ofNat 64 (offset+byte)) := by
  have valid := replay_homes_valid offset member
  refine ⟨privateFrameRegion lexerS3 run.a,by
    simp [SPromote.ShiftedRegions.fixedRegions],?_⟩
  apply Hoare.CoreRules.region_offset_contains (privateFrameRegion lexerS3 run.a)
  · exact run.entry.frameNoWrap
  · change offset+byte < 25904
    omega

theorem replay_initial_memory (run : Run 1) (bits : Nat) :
    ReplayMemory run.a bits (originalInitial run) run.target := by
  refine ⟨?_,?_⟩
  · intro address member
    rcases member.1 with ordinary | pool
    · exact replay_initial_ordinary run address ordinary
    · obtain ⟨byte,bound,rfl⟩ := pool
      exact ⟨replay_initial_pool run byte bound,replay_initial_initialized run _⟩
  · intro offset member _ byte bound
    exact replay_initial_ordinary run _ (replay_initial_home_ordinary run offset member byte bound)

theorem replay_initial_live (run : Run 1) (bits : Nat) :
    ReplayLive bits (originalInitial run).machine run.target.machine := by
  intro key _
  by_cases physical : key < 31
  · simp only [SShape.Split.Values.view,SPromote.WordView.view,physical,↓reduceDIte]
    rfl
  · by_cases flags : key = 32
    · subst key
      rfl
    · simp only [SShape.Split.Values.view,SPromote.WordView.view,physical,flags,↓reduceDIte,
        Nat.not_lt_zero,and_false,ite_false]

#print axioms replay_initial_memory
#print axioms replay_initial_live
end SDscan.Split.InlineIdent
