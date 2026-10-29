import SClean.IRObservation
import SClean.ReferenceCompletion

/-!
[inferred] Every admitted clean caller has an actual complete safe frozen-IR
run with the reference observation. This closes the IR half of the composition;
it supplies no cleaned-machine completion and is not the requested headline.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — instantiate pool relocation with the closed promotion theorem and actual entry contracts.
-/
namespace SClean.IRComplete
open Validator Showcase.FragmentV1 Lower.FragmentV1 IREnvironment
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem transport (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machineEntry : MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a memory target)
    (artifact : FragmentV1Machine.ArtifactEntryFor lexerS3 cleanImage.toArtifact a target)
    (base : Nat) (space : ReferenceEntry.Space a base target) (ir : Config)
    (started : entryStart lexerS3 (ReferenceEntry.input a base) (ReferenceEntry.state a base target).machine.mem = .ok ir)
    (fuel : Nat) (result : Result) (observation : Observation)
    (ran : Showcase.FragmentV1.run lexerS3 fuel ir = result)
    (observed : observeResult (ReferenceEntry.input a base) result = some observation) :
    ∃ cleanIR cleanResult, entryStart lexerS3 a memory = .ok cleanIR ∧
      Showcase.FragmentV1.run lexerS3 fuel cleanIR = cleanResult ∧ observeResult a cleanResult = some observation ∧
      AccessSafe lexerS3 a fuel cleanIR ∧ ImmutablePreserved lexerS3 a cleanIR.state.mem cleanResult.config.state.mem := by
  let sourceMemory := (ReferenceEntry.state a base target).machine.mem
  let sourceInput := ReferenceEntry.input a base
  let sourcePool := BitVec.ofNat 64 base+BitVec.ofNat 64 35940
  let targetPool := a.imageBase+BitVec.ofNat 64 24108
  have sourceContract : InputContract lexerS3 sourceInput sourceMemory := ReferenceContract.admitted a memory target contract machineEntry artifact space
  have irEq : ir = Lexer.RootSplit.Init.config sourceInput sourceMemory :=
    (Except.ok.inj (started.symm.trans (Validator.S3.entry_start sourceInput sourceMemory)))
  subst ir
  let cleanIR := Lexer.RootSplit.Init.config a memory
  have initialRelated : IRRelation.Related sourceInput sourcePool targetPool
      (Lexer.RootSplit.Init.config sourceInput sourceMemory) cleanIR := IRRelation.entry a base memory target contract machineEntry artifact space
  have initialOrigins : Origins sourceInput (Lexer.RootSplit.Init.config sourceInput sourceMemory) :=
    BufferDescriptors.initial _ lexerS3 sourceInput sourceMemory _ started (fun buffer member => ⟨buffer,member,rfl⟩)
  have facts : Facts sourceInput a sourcePool targetPool sourceMemory memory :=
    ⟨SPromote.lexer_promoted_refines.1,sourceContract,contract,rfl,ReferenceContract.pool_list a base,PoolGeometry.clean_pools a target artifact⟩
  obtain ⟨ntok,nref,consumed,outcome,checked⟩ := IRObservation.shape sourceInput result observation observed
  have resultEq : result = ⟨.returned [.bits .w64 ntok,.bits .w64 nref,.bits .w64 consumed],result.config⟩ := by
    cases result with
    | mk resultOutcome resultConfig => cases outcome; rfl
  rw [resultEq] at ran observed
  obtain ⟨final,targetRan,related,safe,immutable⟩ := IRReplay.returned sourceInput a sourcePool targetPool sourceMemory memory facts fuel
    (Lexer.RootSplit.Init.config sourceInput sourceMemory) cleanIR result.config
    [.bits .w64 ntok,.bits .w64 nref,.bits .w64 consumed] initialOrigins initialRelated ran
  refine ⟨cleanIR,⟨.returned [.bits .w64 ntok,.bits .w64 nref,.bits .w64 consumed],final⟩,
    Validator.S3.entry_start a memory,targetRan,?_,safe,immutable⟩
  exact IRObservation.returned a base sourceMemory sourcePool targetPool sourceContract result.config final related ntok nref consumed observation observed


theorem replay (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machineEntry : MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a memory target)
    (artifact : FragmentV1Machine.ArtifactEntryFor lexerS3 cleanImage.toArtifact a target) :
    ∃ ir fuel result observation, entryStart lexerS3 a memory = .ok ir ∧
      Showcase.FragmentV1.run lexerS3 fuel ir = result ∧ observeResult a result = some observation ∧
      AccessSafe lexerS3 a fuel ir ∧ ImmutablePreserved lexerS3 a ir.state.mem result.config.state.mem := by
  obtain ⟨base,space,ir,started,refined,_abi⟩ := ReferenceCompletion.exists_reference a memory target contract machineEntry artifact
  obtain ⟨fuel,_machineFuel,result,_machineResult,observation,ran,observed,_rest⟩ := refined.2.2
  obtain ⟨cleanIR,cleanResult,startedClean,ranClean,observedClean,safe,immutable⟩ :=
    transport a memory target contract machineEntry artifact base space ir started fuel result observation ran observed
  exact ⟨cleanIR,fuel,cleanResult,observation,startedClean,ranClean,observedClean,safe,immutable⟩

#print axioms replay
end SClean.IRComplete
