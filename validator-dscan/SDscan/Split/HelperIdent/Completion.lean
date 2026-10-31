import SDscan.Split.HelperIdent.FinalObservation
import SDscan.Split.HelperIdent.ContextInitial

/-! [inferred] A transferred actual execution closes the frozen row once
the vendor caller transfer is supplied. Fetch, safety, return and observation
all use the same path and final state.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — complete the exact frozen artifact.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

 theorem local_complete (run : Run 0) (instructions : List Instr)
    (located : Word.Located localImage instructions run.target) (safe : Word.Safe instructions run.target)
    (returned : (Word.execute instructions run.target).machine.pc = run.target.entry.machine.x 30)
    (observed : localImage.machine.observation run.a (Word.execute instructions run.target) = some run.observation)
    (abi : ABIFrame run.target.entry.machine (Word.execute instructions run.target).machine) :
    MachineCompletion (after 0) run.a run.target run.observation := by
  have contract := SPromote.ContractMemory.machine run.a run.memory run.target run.contract run.machine
  have entry : ArtifactEntryFor lexerS3 localImage.toArtifact run.a run.target := run.entry
  have input : run.target.entry.input = run.a := by rw [run.entry.canonical]; rfl
  have regions : run.target.entry.regions = entryRegions lexerS3 run.target.entry.input := by rw [run.entry.canonical]; rfl
  have compatible : Word.CompatibleRegions run.target := by
    rw [Word.CompatibleRegions,run.entry.canonical]
    exact contract.2.2.2.2.2.2.2.1
  have extent : run.target.entry.input.imageBytes = 4*localImage.words.length := by rw [input]; exact entry.extent
  have nowrap : run.target.entry.input.imageBase.toNat+4*localImage.words.length ≤ 2^64 := by rw [input,←entry.extent]; exact entry.noWrap
  have fetched := Word.path_fetched lexerS3 localImage instructions run.target local_placement
    (by simpa only [input] using entry.placed) compatible regions (by simpa only [input] using entry.aligned) nowrap extent located safe
  have snapshot : run.target.entry.machine = run.target.machine := by rw [entry.canonical]; rfl
  apply Word.completion_of_path localImage run.a run.target instructions run.observation fetched.1 safe fetched.2
    (target_reserved_path instructions run.target located) compatible input returned
    (by simpa only [input,snapshot] using entry.returnAligned) _ observed abi
  simpa only [input,snapshot] using entry.returnOutside

 theorem proof_of_gate (gateProof : Contextual.GateTransfer) : SDscan.Split.HelperIdentRow := by
  intro run
  obtain ⟨code,actual⟩ := source_path run
  obtain ⟨right,transferred⟩ := Contextual.trace_of_gate gateProof run code 0 (by decide) Contextual.initial_reached
    _ _ (Contextual.initial run) (tail_initial run code actual)
  have sourceFinal := actual.abi
  have targetReserved := SClean.ReservedPath.execute right run.target (target_reserved_path right run.target transferred.located)
  have snapshot : run.target.entry.machine = run.target.machine := by rw [run.entry.canonical]; rfl
  have shared := transferred.exited.registers
  have abi : ABIFrame run.target.entry.machine (Word.execute right run.target).machine := by
    rw [snapshot]
    refine ⟨targetReserved.1,?_,targetReserved.2.2.1,?_,targetReserved.2.2.2.2⟩
    · exact (shared 30 (by decide)).symm.trans sourceFinal.2.1
    · intro q lower upper
      have member : q.val ∈ Contextual.exitLive := by
        have finite : ∀ r : Fin 31, 19 ≤ r.val → r.val ≤ 29 → r.val ∈ Contextual.exitLive := by decide +kernel
        exact finite q lower upper
      exact (shared q member).symm.trans (sourceFinal.2.2.2.1 q lower upper)
  apply local_complete run right transferred.located transferred.safe
    (by rw [snapshot]; exact transferred.exited.targetPC)
    (Contextual.final_observation run _ _ transferred.exited actual.observed) abi

#print axioms proof_of_gate
end SDscan.Split.HelperIdent
