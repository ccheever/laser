import SDscan.Split.Bridge.Observation
import SShape.Headline

/-! [inferred] Conditional Inline assembly from one target replay. Helper's
closed row replaces the unfinished image-1 shadow induction.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — bind observation, safety and ABI to the same target path.
-/
namespace SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000

theorem ReplayPath.completion {stage : Fin 4} {a : EntryInput} {memory : Mem}
    {initial : FragmentV1Machine.State} {observation : Observation} {slots : List Nat}
    (path : ReplayPath stage a initial observation slots)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 (before stage).machine.mem (before stage).machine.initialized
      (before stage).machine.reg a memory initial)
    (entry : ArtifactEntryFor lexerS3 (before stage).toArtifact a initial) :
    MachineCompletion (before stage) a initial observation := by
  have runtime := SClean.ExecutablePath.Runtime.entry lexerS3 (before stage) a initial
    (SPromote.ContractMemory.machine a memory initial contract machine) entry
  have input : initial.entry.input = a := by rw [entry.canonical]; rfl
  have snapshot : initial.entry.machine = initial.machine := by rw [entry.canonical]; rfl
  apply Word.completion_of_path (before stage) a initial path.code observation path.decoded
    path.safe path.inCode path.reserved runtime.compatible input path.returned
    (by simpa only [snapshot] using entry.returnAligned) _ path.observed path.abi
  simpa only [input,snapshot] using entry.returnOutside

theorem shape_completion (old : SShape.Run) :
    MachineCompletion SShape.shapedImage old.a old.target old.observation := by
  obtain ⟨located,safe,returned,observed,abi⟩ := SShape.Split.path_lift_of_rows
    SShape.Split.Control.proof SShape.Split.Safety.proof SShape.Split.Memory.proof SShape.Split.Values.proof old
  exact SShape.PathCompletion.complete old.a old.target old.shaped old.observation old.entry
    (SPromote.ContractMemory.machine old.a old.memory old.target old.contract old.machine)
    located safe returned observed abi

theorem inline_of_stage_replay (bridge : StageReplay 2 []) : InlineIdentRow := by
  intro run
  obtain ⟨old,input,initial,⟨path⟩⟩ := bridge run.a run.memory run.target run.contract run.machine run.entry
  have shape := shape_completion old
  rw [input,initial] at shape
  have observation := inline_observation run old.observation shape
  have completed := path.completion run.contract run.machine run.entry
  rw [observation] at completed
  exact completed

theorem inline_of_bridge (bridge : StageBridge) : InlineIdentRow :=
  inline_of_stage_replay (bridge 2 (Or.inl rfl) [] (by intro offset member; contradiction))

#print axioms inline_of_bridge
#print axioms shape_completion
end SDscan.Split.Bridge
