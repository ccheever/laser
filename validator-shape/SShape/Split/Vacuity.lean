import SShape.SourceWitness
import SShape.Split.Rows
import STune.Split.Vacuity
import SShape.Split.Assembly

/-! [inferred] A concrete empty-input caller admits the real shaped artifact.
The common Run exists through the closed tuned theorem, without any shape row.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — rule out vacuity at the actual entry boundary.
-/
namespace SShape.Split.Vacuity
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option Elab.async false
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def input : EntryInput := STune.Split.Vacuity.input

def raw : Arm64.State := {
  pc := input.imageBase
  sp := 4294967296
  x := fun r => match r.val with
    | 0 => input.source | 1 => 0 | 2 => input.tokens | 3 => 1
    | 4 => input.refusals | 5 => input.scratch | 6 => input.frames | _ => 0
  mem := Overlay shapedImage.toArtifact input.imageBase (fun _ => 10) }

def target : FragmentV1Machine.State := lift lexerS3 input raw

theorem entry : ArtifactEntryFor lexerS3 shapedImage.toArtifact input target := by
  have nowrap : input.imageBase.toNat+4*shapedImage.words.length ≤ 2^64 := by
    rw [DecodeFacts.word_count]
    decide +kernel
  refine {
    compatible := shaped_compatible
    extent := ?_
    pools := rfl
    placed := overlay_placed shapedImage.toArtifact input.imageBase (fun _ => 10) nowrap
    aligned := by decide +kernel
    poolBaseAligned := ?_
    noWrap := by decide +kernel
    entryInCode := ?_
    pc := by rfl
    returnAligned := by decide +kernel
    returnOutside := ?_
    frameAligned := by decide +kernel
    frameNoWrap := by unfold Region.NoWrap; decide +kernel
    canonical := rfl }
  · change 24420 = 4*shapedImage.words.length
    rw [DecodeFacts.word_count]
  · intro pool member
    have alignment := of_decide_eq_true (List.all_eq_true.mp SClean.ReferenceEntry.pool_alignments pool member)
    rw [alignment]
    exact Nat.mod_one _
  · have root := Word.codePC_index lexerS3 shapedImage input shaped_placement
      (by decide +kernel) nowrap 0 (by rw [DecodeFacts.instruction_count]; decide)
    change CodePC shapedImage.words shapedImage.codeBitmap input.imageBase input.imageBase
    simpa using root
  · intro inside
    exact (by decide : ¬ (1048576 ≤ (0 : Nat))) inside.1

theorem machine : MachineEntry lexerS3 shapedImage.machine.mem shapedImage.machine.initialized shapedImage.machine.reg
    input target.machine.mem target :=
  ⟨by intros; rfl,rfl,rfl,rfl,rfl,rfl,rfl,rfl,rfl⟩

theorem contract : InputContract lexerS3 input target.machine.mem := by
  refine ⟨by decide +kernel,by decide +kernel,by decide +kernel,by decide +kernel,
    by decide +kernel,?_,?_,?_,by decide +kernel,?_⟩
  · intro i bound
    change Overlay shapedImage.toArtifact input.imageBase (fun _ => 10) (input.source+BitVec.ofNat 64 (0+i)) = 10
    apply overlay_preserves shapedImage.toArtifact input.imageBase (fun _ => 10)
      ⟨"source",.source,input.source,64,1,false⟩
    · right
      decide +kernel
    · change 65536 ≤ (input.source+BitVec.ofNat 64 (0+i)).toNat ∧
        (input.source+BitVec.ofNat 64 (0+i)).toNat < 65536+64
      have sum : (input.source+BitVec.ofNat 64 (0+i)).toNat = 65536+i := by
        change ((65536 : BitVec 64)+BitVec.ofNat 64 (0+i)).toNat = _
        rw [BitVec.toNat_add,BitVec.toNat_ofNat]
        simp only [Nat.zero_add]
        have literal : (65536 : BitVec 64).toNat = 65536 := rfl
        rw [literal,Nat.mod_eq_of_lt (by omega),Nat.mod_eq_of_lt (by omega)]
      rw [sum]
      omega
  · have checked : (entryRegions lexerS3 input).all (fun r =>
        decide (r.base.toNat+r.bytes ≤ 2^64 ∧ r.alignment > 0 ∧ r.base.toNat%r.alignment = 0)) = true := by decide +kernel
    intro region member
    change region.base.toNat+region.bytes ≤ 2^64 ∧ region.alignment > 0 ∧ region.base.toNat%region.alignment = 0
    exact of_decide_eq_true (List.all_eq_true.mp checked region member)
  · have checked : (entryRegions lexerS3 input).all (fun r =>
        (entryRegions lexerS3 input).all (fun s => decide (r ≠ s → r.Compatible s))) = true := by decide +kernel
    intro left leftMember right rightMember
    exact of_decide_eq_true (List.all_eq_true.mp (List.all_eq_true.mp checked left leftMember) right rightMember)
  · exact SPromote.CanonicalPools.matched lexerS3 shapedImage.toArtifact input target entry
      SPromote.CanonicalPools.lexer_distinct SPromote.CanonicalPools.lexer_unique

theorem run_exists : ∃ run : Run, run.a = input ∧ run.target = target := by
  obtain ⟨run,a,_memory,state,_completion⟩ := SourceWitness.paired input target.machine.mem target contract machine entry
  exact ⟨run,a,state⟩

#print axioms run_exists
end SShape.Split.Vacuity
