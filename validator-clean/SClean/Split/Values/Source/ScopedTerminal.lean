/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedTerminal.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.TerminalTrace
import SClean.Split.Values.Source.TerminalStart
import SClean.Split.Values.Source.RelatedRuntime
import SPromote.FrameRuntime

/-!
[inferred] The actual observable source return has a located, safe path whose
ordinary accesses retain public scope. This strengthens the existing terminal
completion without changing its machine semantics or source image.
-- @ref LLP 0002.003#118-s4-the-route — close the terminal row of public lowering.
-/
namespace SClean.Split.Values.Source.ScopedTerminal
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem terminal (caller : PublicLowering.Caller) (ir : Config) (source : FragmentV1Machine.State)
    (outcome : Outcome) (final : Config) (observation : Showcase.FragmentV1.Observation)
    (_regions : BufferProvenance.ConfigRegions (· ≠ "$image") ir)
    (related : PublicLowering.Related caller ir source)
    (halted : Showcase.FragmentV1.step SInline.inlineProgram ir = .halt outcome final)
    (observed : observeResult caller.sourceInput ⟨outcome,final⟩ = some observation)
    (safe : SafeTransition SInline.inlineProgram caller.sourceInput ir.state final.state) :
    ∃ target, PublicLowering.Segment caller source target ∧ target.machine.pc = source.entry.machine.x 30 := by
  have completion := S4Homes.Recipe.terminal SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage
    SInline.recipe_compiles
    (S4Homes.Recipe.expression_correct_of_compile SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage SInline.recipe_compiles)
    caller.sourceInput ir final source outcome observation related halted observed safe
  obtain ⟨fuel,target,run,normal,_observed,dataSafe,fetched,_external,_sp,_link,_immutable,_abi,_reserved⟩ := completion
  change FragmentV1Machine.run fuel source = some target at run
  change FragmentV1Machine.DataSafe caller.sourceInput fuel source at dataSafe
  change FragmentV1Machine.FetchedPCsValid SInline.inlineRecipeImage.words SInline.inlineRecipeImage.codeBitmap fuel source at fetched
  have entry := Word.run_entry run
  change target.machine.pc = target.entry.machine.x 30 at normal
  rw [entry] at normal
  obtain ⟨instructions,length,decoded,executed⟩ := SourceExecution.path fuel source target run
  have pathSafe := SourceExecution.safe caller.sourceInput instructions source decoded (length.symm ▸ dataSafe)
  have inCode := SourceExecution.in_code instructions source decoded (length.symm ▸ fetched)
  have runtime := RelatedRuntime.valid caller ir source related
  have located := SourceLocated.path caller.input.imageBase (source.entry.machine.x 30) instructions source runtime
    (RelatedRuntime.aligned caller ir source related) decoded pathSafe inCode
  have start := TerminalStart.facts caller ir final source outcome observation related halted observed
  have nowrap : caller.input.frames.toNat+25904 ≤ 2^64 := by
    simpa only [privateFrameRegion,Region.NoWrap,SInline.entry_eq,FrameRuntime.extent,
      PublicLowering.Caller.sourceInput,ShiftedInput.source] using related.artifactEntry.frameNoWrap
  have scope := TerminalTrace.scope caller.input.frames caller.input.imageBase (source.entry.machine.x 30)
    instructions source 1578 (by omega) (by omega) runtime nowrap related.frameBase start.1 start.2 decoded pathSafe inCode
    (by rw [executed]; exact normal)
  exact ⟨target,⟨instructions,executed.symm,located,pathSafe,scope⟩,normal⟩

#print axioms terminal
end SClean.Split.Values.Source.ScopedTerminal
