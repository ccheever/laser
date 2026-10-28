import SPromote.Trace
import SPromote.SourceFootprint
import SPromote.ObservationInput
import SPromote.AbiTransport

/-!
[inferred] Complete encoded refinement transport once the source footprint and
raw-entry adapters are supplied. These hypotheses remain explicit; this is
not the requested unconditional frozen-source headline.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose one actual promoted run with observation, ABI and all safety conjuncts.
-/
namespace SPromote.MachineComposition
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem root_bounds : SuccessorBounds.Valid 0 0 := by
  exact ⟨by decide +kernel,by decide +kernel,by decide +kernel⟩

theorem complete (sourceInput targetInput : EntryInput) (source target : FragmentV1Machine.State)
    (observation : Showcase.FragmentV1.Observation)
    (sourceContract : InputContract lexerS3 sourceInput source.machine.mem)
    (targetContract : InputContract lexerS3 targetInput target.machine.mem)
    (sourceEntry : ArtifactEntryFor lexerS3 SInline.inlineRecipeImage.toArtifact sourceInput source)
    (targetEntry : ArtifactEntryFor lexerS3 promotedImage.toArtifact targetInput target)
    (base : sourceInput.imageBase = targetInput.imageBase+72)
    (visible : ObservationInput.Same sourceInput targetInput)
    (registers : source.machine.x = target.machine.x) (stack : source.machine.sp = target.machine.sp)
    (vectors : source.machine.v = target.machine.v)
    (related : Boundary.Related targetInput.frames targetInput.imageBase (source.machine.x 30) 0 0 source target)
    (regions : SafetyTransfer.Regions source target)
    (completion : MachineCompletion SInline.inlineRecipeImage sourceInput source observation)
    (sourceScope : ∀ fuel final, FragmentV1Machine.run fuel source = some final →
      FragmentV1Machine.ExternalReturnOnlyAtCompletion SInline.inlineRecipeImage.words fuel source →
      SourceFootprint.Scoped targetInput.frames targetInput.imageBase fuel source) :
    MachineCompletion promotedImage targetInput target observation := by
  obtain ⟨fuel,final,run,normal,observed,dataSafe,fetched,external,_sp,_link,_immutable,abi,_reserved⟩ := completion
  change FragmentV1Machine.DataSafe sourceInput fuel source at dataSafe
  change FragmentV1Machine.FetchedPCsValid SInline.inlineRecipeImage.words SInline.inlineRecipeImage.codeBitmap fuel source at fetched
  have footprint := sourceScope fuel final run external
  have sourceRuntime := SourceRuntime.entry sourceInput source targetInput.imageBase sourceContract sourceEntry base
  have targetRuntime := FrameRuntime.entry targetInput target targetEntry
  have targetSnapshot := PathCompletion.snapshot targetInput target targetEntry
  have sourceSnapshot : source.entry.machine = source.machine := by rw [sourceEntry.canonical]; rfl
  have finalEntry := Word.run_entry run
  change final.machine.pc = final.entry.machine.x 30 at normal
  rw [finalEntry,sourceSnapshot] at normal
  obtain ⟨instructions,length,decoded,executed⟩ := SourceExecution.path fuel source final run
  have safe := SourceExecution.safe sourceInput instructions source decoded (by simpa only [length] using dataSafe)
  have inCode := SourceExecution.in_code instructions source decoded (by simpa only [length] using fetched)
  have scope := SourceFootprint.path targetInput.frames targetInput.imageBase instructions source decoded (by simpa only [length] using footprint)
  have entryCode : target.entry.input.imageBase = targetInput.imageBase := congrArg EntryInput.imageBase targetSnapshot.1
  obtain ⟨promoted,located,targetSafe,endpoint⟩ := Trace.simulate targetInput.frames targetInput.imageBase (source.machine.x 30)
    instructions source target 0 0 root_bounds related sourceRuntime targetRuntime regions entryCode decoded safe inCode scope
    (by rw [executed]; exact normal)
  rw [executed] at endpoint
  have sourceObserved : SInline.inlineRecipeImage.machine.observation targetInput final = some observation := by
    rw [←ObservationInput.machine sourceInput targetInput visible final]
    exact observed
  have extent : 4*8985 ≤ targetInput.imageBytes := by
    rw [targetEntry.extent,DecodeFacts.word_count]
    decide
  have targetObserved := Observation.machine targetInput target.machine.mem targetContract extent final (Word.execute promoted target)
    (source.machine.x 30) endpoint observation sourceObserved
  rw [sourceSnapshot] at abi
  have finalAbi := AbiTransport.frame source.machine target.machine final (Word.execute promoted target)
    targetInput.frames targetInput.imageBase (source.machine.x 30) endpoint registers stack vectors abi
  have targetReturn : (Word.execute promoted target).machine.pc = target.entry.machine.x 30 :=
    endpoint.targetPC.trans ((congrFun registers 30).trans (congrArg (fun machine : Arm64.State => machine.x 30) targetSnapshot.2.2).symm)
  apply PathCompletion.complete targetInput target promoted observation targetEntry targetContract located targetSafe targetReturn targetObserved
  rw [targetSnapshot.2.2]
  exact finalAbi

#print axioms complete
end SPromote.MachineComposition
