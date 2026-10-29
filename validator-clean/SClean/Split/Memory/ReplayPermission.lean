import SClean.Split.Memory.SourceTwin
import SClean.Split.Memory.ReplayReads

/-!
[inferred] Permission at two disjoint source images identifies a genuine
caller range. Neither numerical equality nor a symbolic read name is used
as a substitute for the two actual access permissions.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close common-read region selection once source replay equates its address.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem allowed_range_or_image (run : Run) (source : FragmentV1Machine.State) (event : Lower.Access)
    (regions : source.entry.regions = entryRegions lexerS3 (ReferenceEntry.input run.a run.base))
    (positive : 0 < event.bytes) (allowed : FragmentV1Machine.AccessAllowed source event) :
    CallerRange run.a event.addr event.bytes ∨
      InsideImage SPromote.promotedImage.words (BitVec.ofNat 64 run.base) event.addr := by
  obtain ⟨_,region,member,nowrap,lower,upper,_⟩ := allowed
  rw [regions,ReferenceContract.split] at member
  rcases List.mem_append.mp member with common | special
  · exact Or.inl ⟨region,common,nowrap,lower,upper⟩
  · apply Or.inr
    rw [InsideImage,SPromote.DecodeFacts.word_count]
    simp only [List.mem_cons,List.not_mem_nil,or_false] at special
    rcases special with rfl | rfl
    · change (BitVec.ofNat 64 run.base).toNat ≤ event.addr.toNat ∧
        event.addr.toNat < (BitVec.ofNat 64 run.base).toNat+4*9063
      change (BitVec.ofNat 64 run.base).toNat ≤ event.addr.toNat at lower
      change event.addr.toNat+event.bytes ≤ (BitVec.ofNat 64 run.base).toNat+36252 at upper
      constructor <;> omega
    · rw [ReferenceEntry.base_value run.space]
      change (ReferenceContract.pool run.base).base.toNat ≤ event.addr.toNat at lower
      change event.addr.toNat+event.bytes ≤ (ReferenceContract.pool run.base).base.toNat+309 at upper
      rw [ReferenceContract.pool_base run.space] at lower upper
      constructor <;> omega

theorem caller_range_of_twin (run : Run) (twin : SourceTwin run)
    (source target : FragmentV1Machine.State) (event : Lower.Access)
    (sourceRegions : source.entry.regions = entryRegions lexerS3 (ReferenceEntry.input run.a run.base))
    (targetRegions : target.entry.regions = entryRegions lexerS3 (ReferenceEntry.input run.a twin.copy.base))
    (positive : 0 < event.bytes)
    (sourceAllowed : FragmentV1Machine.AccessAllowed source event)
    (targetAllowed : FragmentV1Machine.AccessAllowed target event) : CallerRange run.a event.addr event.bytes := by
  rcases allowed_range_or_image run source event sourceRegions positive sourceAllowed with common | left
  · exact common
  · rcases allowed_range_or_image (twin.copy.asRun run) target event targetRegions positive targetAllowed with common | right
    · exact common
    · have separate := twin.images
      change (BitVec.ofNat 64 twin.copy.base).toNat+36252 ≤ (BitVec.ofNat 64 run.base).toNat ∨
        (BitVec.ofNat 64 run.base).toNat+36252 ≤ (BitVec.ofNat 64 twin.copy.base).toNat at separate
      rw [InsideImage,SPromote.DecodeFacts.word_count] at left right
      rcases separate with before | after
      · exact False.elim ((Nat.not_lt_of_ge left.1) (Nat.lt_of_lt_of_le right.2 before))
      · exact False.elim ((Nat.not_lt_of_ge right.1) (Nat.lt_of_lt_of_le left.2 after))

#print axioms caller_range_of_twin
end SClean.Split.Memory.Replay
