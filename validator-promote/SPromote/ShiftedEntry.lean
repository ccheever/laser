import SPromote.ShiftedInput
import SInline.Complete

/-!
[inferred] Build the corresponding source raw machine by overlaying its full
image at the shifted base. Physical caller registers and data pointers stay
unchanged; initialized bytes are the canonical source-entry ghost.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — construct real source artifact entries for target callers.
-/
namespace SPromote.ShiftedEntry
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def raw (a : EntryInput) (target : FragmentV1Machine.State) : Arm64.State :=
  {target.machine with
    pc := (ShiftedInput.source a).imageBase
    mem := Overlay SInline.inlineRecipeImage.toArtifact (ShiftedInput.source a).imageBase target.machine.mem}

def state (a : EntryInput) (target : FragmentV1Machine.State) : FragmentV1Machine.State :=
  lift lexerS3 (ShiftedInput.source a) (raw a target)

theorem target_no_wrap (a : EntryInput) (target : FragmentV1Machine.State)
    (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target) : a.imageBase.toNat+4*9063 ≤ 2^64 := by
  have bound := entry.noWrap
  rw [entry.extent,DecodeFacts.word_count] at bound
  exact bound

theorem artifact (a : EntryInput) (target : FragmentV1Machine.State)
    (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target) :
    ArtifactEntryFor lexerS3 SInline.inlineRecipeImage.toArtifact (ShiftedInput.source a) (state a target) := by
  have nowrap := target_no_wrap a target entry
  have sourceNoWrap := ShiftedInput.no_wrap a nowrap
  have aligned := ShiftedInput.aligned a nowrap entry.aligned
  refine {
    compatible := SInline.lexer_inline_recipe_refines.2.1
    extent := by simp only [ShiftedInput.source,ImageTail.source_words]
    pools := ?_
    placed := overlay_placed SInline.inlineRecipeImage.toArtifact (ShiftedInput.source a).imageBase target.machine.mem sourceNoWrap
    aligned := aligned
    poolBaseAligned := ShiftedInput.pool_aligned a nowrap entry.poolBaseAligned
    noWrap := by simpa only [ShiftedInput.source,ImageTail.source_words] using sourceNoWrap
    entryInCode := ?_
    pc := ?_
    returnAligned := entry.returnAligned
    returnOutside := ?_
    frameAligned := entry.frameAligned
    frameNoWrap := entry.frameNoWrap
    canonical := rfl }
  · change a.pools = _
    rw [ShiftedInput.pool_entries a]
    exact entry.pools
  · have code := Word.codePC_index SInline.inlineProgram SInline.inlineRecipeImage (ShiftedInput.source a)
      SourcePlacement.placement aligned sourceNoWrap 0 (by rw [SourcePlacement.instruction_count]; decide)
    change CodePC SInline.inlineRecipeImage.words SInline.inlineRecipeImage.codeBitmap (ShiftedInput.source a).imageBase (ShiftedInput.source a).imageBase
    simpa using code
  · change (ShiftedInput.source a).imageBase = (ShiftedInput.source a).imageBase+BitVec.ofNat 64 SInline.inlineRecipeImage.entryOffset
    rw [ImageTail.source_entry]
    simp
  · intro inside
    exact entry.returnOutside (ShiftedInput.inside_target a nowrap (target.machine.x 30) inside)

theorem machine_entry (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (entry : MachineEntry lexerS3 promotedImage.machine.mem promotedImage.machine.initialized promotedImage.machine.reg a memory target) :
    MachineEntry lexerS3 SInline.inlineRecipeImage.machine.mem SInline.inlineRecipeImage.machine.initialized SInline.inlineRecipeImage.machine.reg
      (ShiftedInput.source a) (raw a target).mem (state a target) := by
  rcases entry with ⟨_,_,r0,r1,r2,r3,r4,r5,r6⟩
  exact ⟨by intros; rfl,rfl,r0,r1,r2,r3,r4,r5,r6⟩

theorem physical (a : EntryInput) (target : FragmentV1Machine.State) :
    (state a target).machine.x = target.machine.x ∧ (state a target).machine.sp = target.machine.sp ∧
      (state a target).machine.v = target.machine.v ∧ (state a target).machine.flags = target.machine.flags := ⟨rfl,rfl,rfl,rfl⟩

#print axioms artifact
#print axioms machine_entry
end SPromote.ShiftedEntry
