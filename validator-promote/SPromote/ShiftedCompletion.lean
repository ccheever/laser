import SPromote.ShiftedReplay
import SPromote.MachineComposition
import SPromote.CompletionUnique

/-!
[inferred] Frozen-source completion and checked observations survive the
shifted code overlay. Source memory scope remains an explicit hypothesis.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose the exact source headline with promoted executable completion.
-/
namespace SPromote.ShiftedCompletion
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1 FragmentV1Machine S4Shape.V2.RootMemory
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem observed_not_exhausted (a : EntryInput) (result : Result) (observation : Showcase.FragmentV1.Observation)
    (observed : observeResult a result = some observation) : result.outcome ≠ .exhausted := by
  intro exhausted
  simp only [observeResult,exhausted] at observed
  contradiction

theorem source (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 promotedImage.machine.mem promotedImage.machine.initialized promotedImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target) :
    ∃ ir fuel result observation, entryStart lexerS3 a memory = .ok ir ∧ run lexerS3 fuel ir = result ∧
      observeResult a result = some observation ∧ AccessSafe lexerS3 a fuel ir ∧
      ImmutablePreserved lexerS3 a ir.state.mem result.config.state.mem ∧
      MachineCompletion SInline.inlineRecipeImage (ShiftedInput.source a) (ShiftedEntry.state a target) observation := by
  have sourceContract := ShiftedContract.input a memory target contract machine entry
  have sourceMachine := ShiftedEntry.machine_entry a memory target machine
  have sourceArtifact := ShiftedEntry.artifact a target entry
  obtain ⟨c,d,nf,nv,rf,rv,o,startF,startV,runF,runV,observedF,observedV,safeF,_safeV,immutableF,_immutableV⟩ :=
    ShiftedReplay.paired_completion a memory target contract machine entry
  have contractV : InputContract SInline.inlineProgram (ShiftedInput.source a) (ShiftedEntry.state a target).machine.mem := by
    rw [SInline.input_contract_eq]
    exact sourceContract
  obtain ⟨shifted,nf',rf',startF',runF',observedF',_safeF',_immutableF'⟩ :=
    (SInline.source_transport_of_indentation ShiftedReplay.indentation).2 _ _ _ _ _ _ contractV startV runV observedV
  obtain ⟨canonical,startCanonical,pointwise,abi⟩ := SInline.lexer_inline_recipe_refines.2.2.2
    (ShiftedInput.source a) (ShiftedEntry.state a target).machine.mem (ShiftedEntry.state a target)
    sourceContract sourceMachine sourceArtifact
  rcases pointwise with ⟨_extent,_placed,irFuel,machineFuel,irResult,machineResult,ownObservation,
    irRun,irObserved,machineRun,returned,machineObserved,_irSafe,_irImmutable,dataSafe,fetched,external,sp,link,immutable⟩
  have starts : canonical = shifted := Except.ok.inj (startCanonical.symm.trans startF')
  subst canonical
  have results := completed_results_equal lexerS3 shifted irFuel nf' irResult rf' irRun runF'
    (observed_not_exhausted _ _ _ irObserved) (observed_not_exhausted _ _ _ observedF')
  have observations : ownObservation = o := Option.some.inj (irObserved.symm.trans (results.symm ▸ observedF'))
  have framed := abi machineFuel machineResult machineRun external
  have snapshot : (ShiftedEntry.state a target).entry.machine = (ShiftedEntry.state a target).machine := rfl
  refine ⟨c,nf,rf,o,startF,runF,observedF,safeF,immutableF,machineFuel,machineResult,
    machineRun,returned,?_,dataSafe,fetched,external,sp,link,immutable,?_,framed.2⟩
  · rw [←observations]
    exact machineObserved
  · rw [snapshot]
    exact framed.1

theorem pointwise (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 promotedImage.machine.mem promotedImage.machine.initialized promotedImage.machine.reg a memory target)
    (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target)
    (sourceScope : ∀ fuel final, FragmentV1Machine.run fuel (ShiftedEntry.state a target) = some final →
      ExternalReturnOnlyAtCompletion SInline.inlineRecipeImage.words fuel (ShiftedEntry.state a target) →
      SourceFootprint.Scoped a.frames a.imageBase fuel (ShiftedEntry.state a target)) :
    ∃ ir, entryStart lexerS3 a memory = .ok ir ∧ RefinesAt lexerS3 promotedImage.machine a ir target ∧
      ∀ fuel final, FragmentV1Machine.run fuel target = some final →
        ExternalReturnOnlyAtCompletion promotedImage.words fuel target →
        ABIFrame target.machine final.machine ∧ ReservedConstant fuel target := by
  obtain ⟨ir,irFuel,irResult,observation,start,irRun,irObserved,irSafe,irImmutable,sourceCompletion⟩ :=
    source a memory target contract machine entry
  have completion := MachineComposition.complete (ShiftedInput.source a) a (ShiftedEntry.state a target) target observation
    (ShiftedContract.input a memory target contract machine entry) (ContractMemory.machine a memory target contract machine)
    (ShiftedEntry.artifact a target entry) entry rfl (ShiftedInput.observation a) rfl rfl rfl
    (ShiftedBoundary.related a memory target contract machine entry) (ShiftedBoundary.regions a memory target contract entry)
    sourceCompletion sourceScope
  obtain ⟨fuel,final,run,normal,observed,safe,fetched,external,sp,link,immutable,framed,reserved⟩ := completion
  have snapshot := (PathCompletion.snapshot a target entry).2.2
  have rawLink : promotedImage.machine.linkRestored target final := by
    change final.machine.x 30 = target.machine.x 30
    rw [←snapshot]
    exact link
  refine ⟨ir,start,⟨entry.extent,entry.placed,irFuel,fuel,irResult,final,observation,
    irRun,irObserved,run,normal,observed,irSafe,irImmutable,safe,fetched,external,sp,rawLink,immutable⟩,?_⟩
  intro otherFuel otherFinal otherRun otherExternal
  obtain ⟨budgets,finals⟩ := CompletionUnique.equal promotedImage.words target fuel otherFuel final otherFinal
    run otherRun external otherExternal
  subst otherFuel
  subst otherFinal
  rw [snapshot] at framed
  exact ⟨framed,reserved⟩

#print axioms source
#print axioms pointwise
end SPromote.ShiftedCompletion
