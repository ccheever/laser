import SDscan.Split.InlineIdent.Replay.MemoryStep
import SDscan.Split.InlineIdent.Replay.HardwareLive

/-! [inferred] Finish an access-free ordinary step from its actual live outputs and PC.
-- @ref LLP 0002.003#34-producers — the metadata only carries values; semantic output agreement remains explicit.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_free_step (old : SShape.Run) (number next : Nat) (numberBound : number < 4669)
    (facts : ReplayFacts number) (edge : next ∈ (replayRow number).next) (instruction : Instr)
    (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = instruction) (uses definitions : List Nat)
    (raw : SShape.Split.Values.hardwareEffects instruction = some (uses,definitions))
    (nonstoring : SShape.Split.Control.nonStoring instruction = true) (free : accessFree instruction = true)
    (source target : FragmentV1Machine.State) (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 1) target)
    (entryBase : target.entry.input.imageBase = old.a.imageBase)
    (sourcePC : source.machine.pc = old.a.imageBase+BitVec.ofNat 64 (4*(replayRow number).index))
    (pc : source.machine.pc = target.machine.pc)
    (memory : ReplayMemory old.a (replayRow number).live source target)
    (nextLive : ReplayLive (replayRow next).live (Word.exec instruction source).machine (Word.exec instruction target).machine)
    (nextPC : (Word.exec instruction source).machine.pc = (Word.exec instruction target).machine.pc) :
    MemoryStepResult old number next instruction source target := by
  have targetSafe : ∀ event ∈ Lower.accesses instruction target.machine, AccessAllowed target event := by
    intro event member
    rw [free_accesses instruction free target.machine] at member
    contradiction
  have scope := replay_regular_scope number numberBound helper inlineSite
  have targetPC : target.machine.pc = target.entry.input.imageBase+BitVec.ofNat 64 (4*(replayRow number).index) := by
    rw [←pc,sourcePC,entryBase]
  have fetched := replay_regular_fetch (replayRow number).index facts.indexBound scope.1 scope.2 target runtime targetPC
  have nextMemory := replay_memory_nonstoring old.a (replayRow number).live (replayRow next).live source target
    [instruction] [instruction] memory (by intro other member; exact List.mem_singleton.mp member ▸ nonstoring)
    (by intro other member; exact List.mem_singleton.mp member ▸ nonstoring)
    (replay_nonstoring_home_carry number next facts edge instruction uses definitions helper inlineSite actual raw nonstoring)
  refine ⟨?_,fetched.2,targetSafe,runtime.after instruction targetSafe,nextLive,nextMemory,nextPC⟩
  rw [actual] at fetched
  exact fetched.1

#print axioms replay_free_step
end SDscan.Split.InlineIdent
