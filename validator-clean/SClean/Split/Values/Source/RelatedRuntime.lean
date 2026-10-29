/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/RelatedRuntime.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.PublicLowering
import SPromote.SourceLocated

/-!
[inferred] A source home relation supplies the runtime metadata at internal
IR boundaries, without assuming that the current machine is a raw entry.
-- @ref LLP 0002.003#118-s4-the-route — reuse actual source placement and the saved external return inside lowering rows.
-/
namespace SClean.Split.Values.Source.RelatedRuntime
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem valid (caller : PublicLowering.Caller) (ir : Config) (source : FragmentV1Machine.State)
    (related : PublicLowering.Related caller ir source) :
    SourceRuntime.Valid caller.input.imageBase (source.entry.machine.x 30) source := by
  have artifact := (SInline.artifact_entry_iff SInline.inlineRecipeImage.toArtifact caller.sourceInput
    (lift SInline.inlineProgram caller.sourceInput source.entry.machine)).mp related.artifactEntry
  rw [SInline.lift_eq] at artifact
  have contract : InputContract lexerS3 caller.sourceInput source.entry.machine.mem := by
    rw [←SInline.input_contract_eq]
    exact related.entryContract
  have initial := SourceRuntime.entry caller.sourceInput (lift lexerS3 caller.sourceInput source.entry.machine)
    caller.input.imageBase contract artifact rfl
  refine {
    entryCode := (congrArg EntryInput.imageBase related.snapshot.1).trans rfl
    placed := ?_
    compatible := ?_
    regions := ?_
    nowrap := ?_
    extent := ?_
    hostOutside := initial.hostOutside
    hostNotCode := initial.hostNotCode }
  · simpa only [related.snapshot.1] using related.placed
  · rw [Word.CompatibleRegions,related.snapshot.2,SInline.regions_eq]
    simpa only [SInline.regions_eq] using related.entryContract.2.2.2.2.2.2.2.1
  · rw [related.snapshot.1,related.snapshot.2,SInline.regions_eq]
  · simpa only [FragmentV1Machine.lift,related.snapshot.1] using initial.nowrap
  · simpa only [related.snapshot.1] using related.extent

theorem aligned (caller : PublicLowering.Caller) (ir : Config) (source : FragmentV1Machine.State)
    (related : PublicLowering.Related caller ir source) : source.entry.input.imageBase.toNat%4 = 0 := by
  rw [related.snapshot.1]
  exact related.artifactEntry.aligned

#print axioms valid
end SClean.Split.Values.Source.RelatedRuntime
