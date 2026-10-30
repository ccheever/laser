import SDscan.SourceWitness
import STune.Split.Vacuity

/-! [observed] Concrete canonical empty-input callers for all five images.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exhibit admission separately from any semantic transfer row.
-/
namespace SDscan.Split.Vacuity
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option Elab.async false
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def input : EntryInput := STune.Split.Vacuity.input

def raw (stage : Fin 5) : Arm64.State := {
  pc := input.imageBase
  sp := 4294967296
  x := fun r => match r.val with
    | 0 => input.source | 1 => 0 | 2 => input.tokens | 3 => 1
    | 4 => input.refusals | 5 => input.scratch | 6 => input.frames | _ => 0
  mem := Overlay (imageAt stage).toArtifact input.imageBase (fun _ => 10) }

def target (stage : Fin 5) : FragmentV1Machine.State := lift lexerS3 input (raw stage)

theorem entry (stage : Fin 5) : ArtifactEntryFor lexerS3 (imageAt stage).toArtifact input (target stage) := by
  have nowrap : input.imageBase.toNat+4*(imageAt stage).words.length ≤ 2^64 := by
    rw [word_count stage]
    decide +kernel
  refine {
    compatible := compatible stage
    extent := ?_
    pools := rfl
    placed := overlay_placed (imageAt stage).toArtifact input.imageBase (fun _ => 10) nowrap
    aligned := by decide +kernel
    poolBaseAligned := ?_
    noWrap := by decide +kernel
    entryInCode := ?_
    pc := by rfl
    returnAligned := by change (0 : BitVec 64).toNat % 4 = 0; decide +kernel
    returnOutside := ?_
    frameAligned := by decide +kernel
    frameNoWrap := by unfold Region.NoWrap; decide +kernel
    canonical := rfl }
  · change 24420 = 4*(imageAt stage).words.length
    rw [word_count stage]
  · intro pool member
    have alignment := of_decide_eq_true (List.all_eq_true.mp SClean.ReferenceEntry.pool_alignments pool member)
    rw [alignment]
    exact Nat.mod_one _
  · change CodePC (imageAt stage).words (imageAt stage).codeBitmap input.imageBase input.imageBase
    refine ⟨by decide +kernel,⟨by decide +kernel,?_⟩,?_⟩
    · rw [word_count]; decide +kernel
    · simp only [Nat.sub_self,Nat.zero_div]
      change (List.replicate (codePrefix stage) true ++ _)[0]? = some true
      have positive : 0 < codePrefix stage := by unfold codePrefix; split <;> decide
      rw [List.getElem?_append_left (by simpa using positive)]
      simp [positive]
  · intro inside
    exact (by decide : ¬ (1048576 ≤ (0 : Nat))) inside.1

theorem machine (stage : Fin 5) : MachineEntry lexerS3 (imageAt stage).machine.mem (imageAt stage).machine.initialized (imageAt stage).machine.reg
    input (target stage).machine.mem (target stage) :=
  ⟨by intros; rfl,rfl,rfl,rfl,rfl,rfl,rfl,rfl,rfl⟩

theorem contract (stage : Fin 5) : InputContract lexerS3 input (target stage).machine.mem := by
  refine ⟨by decide +kernel,by decide +kernel,by decide +kernel,by decide +kernel,
    by change utf8 [] = true; decide +kernel,?_,?_,?_,by decide +kernel,?_⟩
  · intro i bound
    change Overlay (imageAt stage).toArtifact input.imageBase (fun _ => 10) (input.source+BitVec.ofNat 64 (0+i)) = 10
    apply overlay_preserves (imageAt stage).toArtifact input.imageBase (fun _ => 10)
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
  · exact SPromote.CanonicalPools.matched lexerS3 (imageAt stage).toArtifact input (target stage) (entry stage)
      SPromote.CanonicalPools.lexer_distinct SPromote.CanonicalPools.lexer_unique

end SDscan.Split.Vacuity
