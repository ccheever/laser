import SShape.Run

/-! [inferred] All admitted shaped callers have an actual returning tuned path
and a frozen-IR run with the same observation, before any shape row is assumed.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose only with the closed tuned headline.
-/
namespace SShape.SourceWitness
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option Elab.async false
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem paired (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 shapedImage.machine.mem shapedImage.machine.initialized shapedImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 shapedImage.toArtifact a target) :
    ∃ run : Run, run.a = a ∧ run.memory = memory ∧ run.target = target ∧
      ∃ ir fuel result, entryStart lexerS3 a memory = .ok ir ∧ Showcase.FragmentV1.run lexerS3 fuel ir = result ∧
        observeResult a result = some run.observation ∧ AccessSafe lexerS3 a fuel ir ∧
        ImmutablePreserved lexerS3 a ir.state.mem result.config.state.mem := by
  have sourceContract := Reference.admitted a memory target contract machine entry
  have sourceEntry := Reference.artifact a target entry
  obtain ⟨ir,started,refined,abi⟩ := STune.lexer_tuned_refines.2.2.2 a
    (Reference.state a target).machine.mem (Reference.state a target) sourceContract
    (Reference.machine a memory target machine) sourceEntry
  rcases refined with ⟨_extent,_placed,irFuel,machineFuel,irResult,machineResult,observation,
    irRun,irObserved,machineRun,returned,machineObserved,_irSafe,_irImmutable,dataSafe,fetched,external,sp,link,immutable⟩
  change machineResult.machine.x 30 = (Reference.state a target).machine.x 30 at link
  have framed := abi machineFuel machineResult machineRun external
  have snapshot : (Reference.state a target).entry.machine = (Reference.state a target).machine := rfl
  have completion : MachineCompletion STune.tunedImage a (Reference.state a target) observation :=
    ⟨machineFuel,machineResult,machineRun,returned,machineObserved,dataSafe,fetched,external,sp,
      by simpa only [snapshot] using link,immutable,by simpa only [snapshot] using framed.1,framed.2⟩
  obtain ⟨instructions,located,safe,host,observed,sourceAbi,_reserved⟩ := SClean.ExecutablePath.from_completion
    lexerS3 STune.tunedImage a (Reference.state a target) observation STune.tuned_placement sourceContract sourceEntry completion
  obtain ⟨originalIR,originalResult,originalStart,originalRun,originalObserved,originalSafe,originalImmutable⟩ :=
    SourceIR.transport a memory target contract machine entry ir started irFuel irResult observation irRun irObserved
  exact ⟨⟨a,memory,target,observation,instructions,contract,machine,entry,located,safe,host,observed,sourceAbi⟩,
    rfl,rfl,rfl,originalIR,irFuel,originalResult,originalStart,originalRun,originalObserved,originalSafe,originalImmutable⟩

#print axioms paired
end SShape.SourceWitness
