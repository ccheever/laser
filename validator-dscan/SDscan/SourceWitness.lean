import SDscan.Split.Rows
import SPromote.SourceExecution

/-! [inferred] Admission and IR transport are closed before any transfer row.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — obtain the source completion from the predecessor theorem, never assume a target result.
-/
namespace SDscan.SourceWitness
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Split
set_option maxRecDepth 1000000
set_option Elab.async false
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem paired (cut : Fin 4) (sourceRefines : Refines lexerS3 (before cut).toArtifact)
    (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 (after cut).machine.mem (after cut).machine.initialized (after cut).machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 (after cut).toArtifact a target) :
    ∃ run : Run cut, run.a = a ∧ run.memory = memory ∧ run.target = target ∧
      ∃ ir fuel result, entryStart lexerS3 a memory = .ok ir ∧ Showcase.FragmentV1.run lexerS3 fuel ir = result ∧
        observeResult a result = some run.observation ∧ AccessSafe lexerS3 a fuel ir ∧
        ImmutablePreserved lexerS3 a ir.state.mem result.config.state.mem := by
  have sourceContract := Reference.admitted cut a memory target contract machine entry
  have sourceEntry := Reference.artifact cut a target entry
  obtain ⟨ir,started,refined,abi⟩ := sourceRefines.2.2.2 a
    (Reference.state cut a target).machine.mem (Reference.state cut a target) sourceContract
    (Reference.machine cut a memory target machine) sourceEntry
  rcases refined with ⟨_extent,_placed,irFuel,machineFuel,irResult,machineResult,observation,
    irRun,irObserved,machineRun,returned,machineObserved,_irSafe,_irImmutable,dataSafe,fetched,external,sp,link,immutable⟩
  change machineResult.machine.x 30 = (Reference.state cut a target).machine.x 30 at link
  have framed := abi machineFuel machineResult machineRun external
  have completion : MachineCompletion (before cut) a (Reference.state cut a target) observation :=
    ⟨machineFuel,machineResult,machineRun,returned,machineObserved,dataSafe,fetched,external,sp,
      link,immutable,framed.1,framed.2⟩
  obtain ⟨originalIR,originalResult,originalStart,originalRun,originalObserved,originalSafe,originalImmutable⟩ :=
    SourceIR.transport cut a memory target contract machine entry ir started irFuel irResult observation irRun irObserved
  exact ⟨⟨a,memory,target,observation,contract,machine,entry,completion⟩,
    rfl,rfl,rfl,originalIR,irFuel,originalResult,originalStart,originalRun,originalObserved,originalSafe,originalImmutable⟩

/-- [observed] All row lanes can recover a safe fetched path, including for a sparse source. -/
theorem path (cut : Fin 4) (run : Run cut) :
    ∃ instructions : List Arm64.Instr,
      Word.Decodes instructions (Reference.state cut run.a run.target) ∧
      Word.Safe instructions (Reference.state cut run.a run.target) ∧
      Word.InCode (before cut).toArtifact instructions (Reference.state cut run.a run.target) ∧
      (Word.execute instructions (Reference.state cut run.a run.target)).machine.pc =
        (Reference.state cut run.a run.target).entry.machine.x 30 ∧
      (before cut).machine.observation run.a (Word.execute instructions (Reference.state cut run.a run.target)) =
        some run.observation ∧
      ABIFrame (Reference.state cut run.a run.target).entry.machine
        (Word.execute instructions (Reference.state cut run.a run.target)).machine := by
  obtain ⟨fuel,final,ran,normal,observed,dataSafe,fetched,_external,_sp,_link,_immutable,abi,_reserved⟩ := run.sourceCompletion
  change FragmentV1Machine.DataSafe run.a fuel (Reference.state cut run.a run.target) at dataSafe
  change FragmentV1Machine.FetchedPCsValid (before cut).words (before cut).codeBitmap fuel
    (Reference.state cut run.a run.target) at fetched
  obtain ⟨instructions,length,decoded,executed⟩ := SPromote.SourceExecution.path fuel _ final ran
  have safe := SPromote.SourceExecution.safe run.a instructions _ decoded (by simpa only [length] using dataSafe)
  have code := SClean.ExecutablePath.in_code (before cut) instructions _ decoded (by simpa only [length] using fetched)
  change final.machine.pc = final.entry.machine.x 30 at normal
  rw [Word.run_entry ran] at normal
  exact ⟨instructions,decoded,safe,code,by rw [executed]; exact normal,
    by rw [executed]; exact observed,by rw [executed]; exact abi⟩

#print axioms paired
#print axioms path
end SDscan.SourceWitness
