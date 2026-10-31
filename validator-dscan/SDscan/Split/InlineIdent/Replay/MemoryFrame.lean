import SDscan.Split.InlineIdent.Replay.Memory

/-! [inferred] A memory frame transports retained bytes and demanded private words.
-- @ref LLP 0002.003#34-producers — equality includes initialized ghosts at each demanded byte.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem replay_memory_framed (a : EntryInput) (before after : Nat)
    (source target nextSource nextTarget : FragmentV1Machine.State)
    (related : ReplayMemory a before source target)
    (retainedSource : ∀ address, ReplayRetained a address →
      nextSource.machine.mem address = source.machine.mem address ∧ nextSource.initialized address = source.initialized address)
    (retainedTarget : ∀ address, ReplayRetained a address →
      nextTarget.machine.mem address = target.machine.mem address ∧ nextTarget.initialized address = target.initialized address)
    (homeCarry : ∀ offset ∈ replayData.homes, ReplayHomeLive after offset → ReplayHomeLive before offset)
    (homesSource : ∀ offset ∈ replayData.homes, ReplayHomeLive after offset → ∀ byte, byte < 8 →
      nextSource.machine.mem (a.frames+BitVec.ofNat 64 (offset+byte)) = source.machine.mem (a.frames+BitVec.ofNat 64 (offset+byte)) ∧
      nextSource.initialized (a.frames+BitVec.ofNat 64 (offset+byte)) = source.initialized (a.frames+BitVec.ofNat 64 (offset+byte)))
    (homesTarget : ∀ offset ∈ replayData.homes, ReplayHomeLive after offset → ∀ byte, byte < 8 →
      nextTarget.machine.mem (a.frames+BitVec.ofNat 64 (offset+byte)) = target.machine.mem (a.frames+BitVec.ofNat 64 (offset+byte)) ∧
      nextTarget.initialized (a.frames+BitVec.ofNat 64 (offset+byte)) = target.initialized (a.frames+BitVec.ofNat 64 (offset+byte))) :
    ReplayMemory a after nextSource nextTarget := by
  refine ⟨SPromote.MemoryFrame.pair_frame _ source target nextSource nextTarget related.retained retainedSource retainedTarget,?_⟩
  intro offset member needed byte bound
  have initial := related.homes offset member (homeCarry offset member needed) byte bound
  have left := homesSource offset member needed byte bound
  have right := homesTarget offset member needed byte bound
  exact ⟨left.1.trans (initial.1.trans right.1.symm),left.2.trans (initial.2.trans right.2.symm)⟩

theorem replay_memory_nonstoring (a : EntryInput) (before after : Nat)
    (source target : FragmentV1Machine.State) (left right : List Instr)
    (related : ReplayMemory a before source target)
    (leftChecked : ∀ instruction ∈ left, SShape.Split.Control.nonStoring instruction = true)
    (rightChecked : ∀ instruction ∈ right, SShape.Split.Control.nonStoring instruction = true)
    (homeCarry : ∀ offset ∈ replayData.homes, ReplayHomeLive after offset → ReplayHomeLive before offset) :
    ReplayMemory a after (Word.execute left source) (Word.execute right target) := by
  have first := SShape.Split.Control.nonStoring_frame left source leftChecked
  have last := SShape.Split.Control.nonStoring_frame right target rightChecked
  exact replay_memory_framed a before after source target _ _ related
    (fun address _ => first address) (fun address _ => last address) homeCarry
    (fun offset _ _ byte _ => first _) (fun offset _ _ byte _ => last _)

#print axioms replay_memory_nonstoring
end SDscan.Split.InlineIdent
