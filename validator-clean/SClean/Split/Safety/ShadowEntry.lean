import SClean.Split.Safety.PoolAccess

/-!
[inferred] A second reference image fits inside the original fresh interval.
The second placement supplies independent safe execution for common-read
provenance, without imposing another premise on Run.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — distinguish common caller permission from image-address coincidence.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] SPromote.promotedImage SClean.cleanImage FragmentV1Machine.Placed FragmentV1Machine.Overlay

def shadowBase (run : Run) : Nat := run.base+65536
def shadowInput (run : Run) : EntryInput := ReferenceEntry.input run.a (shadowBase run)
def shadow (run : Run) : FragmentV1Machine.State := ReferenceEntry.state run.a (shadowBase run) run.target

theorem shadow_memory (run : Run) : (shadow run).machine.mem =
    Overlay SPromote.promotedImage.toArtifact (BitVec.ofNat 64 (shadowBase run)) run.target.machine.mem := by
  dsimp only [shadow,ReferenceEntry.state,FragmentV1Machine.lift,ReferenceEntry.raw]

theorem shadow_input_base (run : Run) : (shadowInput run).imageBase = BitVec.ofNat 64 (shadowBase run) := rfl

theorem shadow_pc (run : Run) : (shadow run).machine.pc = BitVec.ofNat 64 (shadowBase run) := by
  dsimp only [shadow,ReferenceEntry.state,FragmentV1Machine.lift,ReferenceEntry.raw]

theorem promoted_entry_offset : SPromote.promotedImage.toArtifact.entryOffset = 0 := by
  unfold SPromote.promotedImage
  rfl

theorem shadow_base_value (run : Run) : (BitVec.ofNat 64 (shadowBase run)).toNat = shadowBase run := by
  rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt]
  have bound := run.space.bound
  dsimp [shadowBase]
  omega

theorem shadow_no_wrap (run : Run) :
    (shadowInput run).imageBase.toNat+4*SPromote.promotedImage.words.length ≤ 2^64 := by
  change (BitVec.ofNat 64 (shadowBase run)).toNat+4*SPromote.promotedImage.words.length ≤ 2^64
  rw [shadow_base_value,SPromote.DecodeFacts.word_count]
  have bound := run.space.bound
  dsimp [shadowBase]
  omega

theorem shadow_pool_base (run : Run) :
    (ReferenceContract.pool (shadowBase run)).base.toNat = shadowBase run+35940 := by
  change (BitVec.ofNat 64 (shadowBase run)+BitVec.ofNat 64 35940).toNat = _
  rw [Lower.add_toNat _ 35940 (by
    rw [shadow_base_value]
    have bound := run.space.bound
    dsimp [shadowBase]
    omega),shadow_base_value]

theorem shadow_separate (run : Run) (region : Region)
    (member : region ∈ Fresh.forbidden run.a (run.target.machine.x 30)) :
    (SPromote.ShiftedRegions.image (shadowInput run)).Disjoint region ∧
      (ReferenceContract.pool (shadowBase run)).Disjoint region := by
  have gap := run.space.separate region member
  constructor
  · change (BitVec.ofNat 64 (shadowBase run)).toNat+36252 ≤ region.base.toNat ∨
      region.base.toNat+region.bytes ≤ (BitVec.ofNat 64 (shadowBase run)).toNat
    rw [shadow_base_value]
    dsimp [shadowBase]
    omega
  · change (ReferenceContract.pool (shadowBase run)).base.toNat+309 ≤ region.base.toNat ∨
      region.base.toNat+region.bytes ≤ (ReferenceContract.pool (shadowBase run)).base.toNat
    rw [shadow_pool_base]
    dsimp [shadowBase]
    omega

theorem shadow_artifact (run : Run) :
    ArtifactEntryFor lexerS3 SPromote.promotedImage.toArtifact (shadowInput run) (shadow run) := by
  have aligned : (shadowInput run).imageBase.toNat%4 = 0 := by
    change (BitVec.ofNat 64 (shadowBase run)).toNat%4 = 0
    rw [shadow_base_value]
    have alignment := run.space.aligned
    dsimp [shadowBase]
    omega
  have placed : Placed SPromote.promotedImage.words (shadowInput run).imageBase (shadow run).machine.mem := by
    rw [shadow_memory,shadow_input_base]
    exact overlay_placed SPromote.promotedImage.toArtifact (BitVec.ofNat 64 (shadowBase run)) run.target.machine.mem (shadow_no_wrap run)
  refine {
    compatible := SPromote.promoted_compatible
    extent := by change 36252 = 4*SPromote.promotedImage.words.length; rw [SPromote.DecodeFacts.word_count]
    pools := rfl
    placed := placed
    aligned := aligned
    poolBaseAligned := ?_
    noWrap := by have bound := shadow_no_wrap run; rw [SPromote.DecodeFacts.word_count] at bound; exact bound
    entryInCode := ?_
    pc := by rw [shadow_pc,shadow_input_base,promoted_entry_offset]; simp
    returnAligned := run.entry.returnAligned
    returnOutside := ?_
    frameAligned := run.entry.frameAligned
    frameNoWrap := run.entry.frameNoWrap
    canonical := rfl }
  · intro pool member
    have alignment := of_decide_eq_true (List.all_eq_true.mp ReferenceEntry.pool_alignments pool member)
    rw [alignment]
    exact Nat.mod_one _
  · have root := Word.codePC_index lexerS3 SPromote.promotedImage (shadowInput run) SPromote.promoted_placement
      aligned (shadow_no_wrap run) 0 (by rw [SPromote.DecodeFacts.instruction_count]; decide)
    change CodePC SPromote.promotedImage.words SPromote.promotedImage.codeBitmap (shadowInput run).imageBase (shadowInput run).imageBase
    simpa using root
  · have gap := run.space.separate (Fresh.hostRegion (run.target.machine.x 30)) (by simp [Fresh.forbidden])
    change run.base+2^33 ≤ (run.target.machine.x 30).toNat ∨ (run.target.machine.x 30).toNat+1 ≤ run.base at gap
    intro inside
    change (BitVec.ofNat 64 (shadowBase run)).toNat ≤ (run.target.machine.x 30).toNat ∧
      (run.target.machine.x 30).toNat < (BitVec.ofNat 64 (shadowBase run)).toNat+4*SPromote.promotedImage.words.length at inside
    rw [shadow_base_value,SPromote.DecodeFacts.word_count] at inside
    dsimp [shadowBase] at inside
    omega

theorem shadow_preserve (run : Run) (region : Region)
    (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 run.a)
    (address : Addr) (inside : region.Contains address) :
    (shadow run).machine.mem address = run.target.machine.mem address := by
  apply overlay_preserves SPromote.promotedImage.toArtifact (BitVec.ofNat 64 (shadowBase run)) run.target.machine.mem region ?_ address inside
  have separate := (shadow_separate run region (List.mem_append_left _ member)).1
  change (BitVec.ofNat 64 (shadowBase run)).toNat+4*SPromote.promotedImage.words.length ≤ region.base.toNat ∨
    region.base.toNat+region.bytes ≤ (BitVec.ofNat 64 (shadowBase run)).toNat
  rw [SPromote.DecodeFacts.word_count]
  exact separate

end SClean.Split.Safety
