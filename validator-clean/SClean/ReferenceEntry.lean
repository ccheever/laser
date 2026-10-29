import SClean.Fresh
import SPromote.CanonicalPools
import SPromote.DecodeFacts

/-!
[inferred] Construct a genuine larger reference artifact for every cleaned
caller. A fresh image interval preserves the caller's buffers and frame base;
its pool has a different address and still needs semantic transport.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — do not assume that the larger source fits inside the smaller target image.
-/
namespace SClean.ReferenceEntry
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def input (a : EntryInput) (base : Nat) : EntryInput :=
  {a with
    imageBase := BitVec.ofNat 64 base
    imageBytes := 36252
    pools := SPromote.promotedImage.poolOffsets.map (fun off => ⟨off.name,BitVec.ofNat 64 base+BitVec.ofNat 64 off.offset⟩)}

def raw (a : EntryInput) (base : Nat) (target : FragmentV1Machine.State) : Arm64.State :=
  {target.machine with
    pc := BitVec.ofNat 64 base
    mem := Overlay SPromote.promotedImage.toArtifact (BitVec.ofNat 64 base) target.machine.mem}

def state (a : EntryInput) (base : Nat) (target : FragmentV1Machine.State) : FragmentV1Machine.State :=
  lift lexerS3 (input a base) (raw a base target)

structure Space (a : EntryInput) (base : Nat) (target : FragmentV1Machine.State) : Prop where
  aligned : base%16 = 0
  bound : base+2^33 < 2^64
  separate : ∀ region ∈ Fresh.forbidden a (target.machine.x 30),
    base+2^33 ≤ region.base.toNat ∨ region.base.toNat+region.bytes ≤ base

theorem base_value (space : Space a base target) : (BitVec.ofNat 64 base).toNat = base := by
  simp only [BitVec.toNat_ofNat]
  exact Nat.mod_eq_of_lt (by have := space.bound; omega)

theorem nowrap (space : Space a base target) :
    (input a base).imageBase.toNat+4*SPromote.promotedImage.words.length ≤ 2^64 := by
  change (BitVec.ofNat 64 base).toNat+4*SPromote.promotedImage.words.length ≤ 2^64
  rw [base_value space,SPromote.DecodeFacts.word_count]
  have := space.bound
  omega

theorem pool_alignments : lexerS3.constants.all (fun pool => decide (pool.alignment = 1)) = true := by decide +kernel

theorem artifact (a : EntryInput) (base : Nat) (target : FragmentV1Machine.State)
    (space : Space a base target)
    (entry : ArtifactEntryFor lexerS3 cleanImage.toArtifact a target) :
    ArtifactEntryFor lexerS3 SPromote.promotedImage.toArtifact (input a base) (state a base target) := by
  have aligned : (input a base).imageBase.toNat%4 = 0 := by
    change (BitVec.ofNat 64 base).toNat%4 = 0
    rw [base_value space]
    have := space.aligned
    omega
  refine {
    compatible := SPromote.promoted_compatible
    extent := by change 36252 = 4*SPromote.promotedImage.words.length; rw [SPromote.DecodeFacts.word_count]
    pools := rfl
    placed := overlay_placed SPromote.promotedImage.toArtifact (BitVec.ofNat 64 base) target.machine.mem (nowrap space)
    aligned := aligned
    poolBaseAligned := ?_
    noWrap := ?_
    entryInCode := ?_
    pc := ?_
    returnAligned := entry.returnAligned
    returnOutside := ?_
    frameAligned := entry.frameAligned
    frameNoWrap := entry.frameNoWrap
    canonical := rfl }
  · intro pool member
    have one := of_decide_eq_true (List.all_eq_true.mp pool_alignments pool member)
    rw [one]
    exact Nat.mod_one _
  · have bound := nowrap space
    rw [SPromote.DecodeFacts.word_count] at bound
    exact bound
  · have located := Word.codePC_index lexerS3 SPromote.promotedImage (input a base) SPromote.promoted_placement
      aligned (nowrap space) 0 (by rw [SPromote.DecodeFacts.instruction_count]; decide)
    change CodePC SPromote.promotedImage.words SPromote.promotedImage.codeBitmap (input a base).imageBase (input a base).imageBase
    simpa using located
  · change (BitVec.ofNat 64 base) = (BitVec.ofNat 64 base)+BitVec.ofNat 64 0
    simp
  · have member : Fresh.hostRegion (target.machine.x 30) ∈ Fresh.forbidden a (target.machine.x 30) := by
      simp [Fresh.forbidden]
    have disjoint := space.separate _ member
    intro inside
    change (BitVec.ofNat 64 base).toNat ≤ (target.machine.x 30).toNat ∧
      (target.machine.x 30).toNat < (BitVec.ofNat 64 base).toNat+4*SPromote.promotedImage.words.length at inside
    rw [base_value space,SPromote.DecodeFacts.word_count] at inside
    change base+2^33 ≤ (target.machine.x 30).toNat ∨ (target.machine.x 30).toNat+1 ≤ base at disjoint
    omega

theorem machine (a : EntryInput) (base : Nat) (memory : Mem) (target : FragmentV1Machine.State)
    (entry : MachineEntry lexerS3 cleanImage.machine.mem cleanImage.machine.initialized cleanImage.machine.reg a memory target) :
    MachineEntry lexerS3 SPromote.promotedImage.machine.mem SPromote.promotedImage.machine.initialized SPromote.promotedImage.machine.reg
      (input a base) (raw a base target).mem (state a base target) := by
  rcases entry with ⟨_,_,r0,r1,r2,r3,r4,r5,r6⟩
  exact ⟨by intros; rfl,rfl,r0,r1,r2,r3,r4,r5,r6⟩

theorem preserve (a : EntryInput) (base : Nat) (target : FragmentV1Machine.State)
    (space : Space a base target) (region : Region)
    (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a)
    (address : Addr) (inside : region.Contains address) :
    (state a base target).machine.mem address = target.machine.mem address := by
  apply overlay_preserves SPromote.promotedImage.toArtifact (BitVec.ofNat 64 base) target.machine.mem region _ address inside
  have disjoint := space.separate region (List.mem_append_left _ member)
  rw [base_value space,SPromote.DecodeFacts.word_count]
  omega

theorem exists_artifact (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (entry : ArtifactEntryFor lexerS3 cleanImage.toArtifact a target) :
    ∃ base : Nat, Space a base target ∧
      ArtifactEntryFor lexerS3 SPromote.promotedImage.toArtifact (input a base) (state a base target) := by
  obtain ⟨base,aligned,bound,separate⟩ := Fresh.reference a memory target contract entry
  let space : Space a base target := ⟨aligned,bound,separate⟩
  exact ⟨base,space,artifact a base target space entry⟩

#print axioms artifact
#print axioms exists_artifact
end SClean.ReferenceEntry
