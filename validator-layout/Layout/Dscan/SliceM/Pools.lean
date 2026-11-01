import Layout.Dscan.SliceM.Facts

/-! [observed] The preserved suffix transports the declared pool bytes;
alignment is taken from the declaration-specific acceptance check.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve exact declared bytes and exclude suffix padding from the pool.
-/
namespace Layout.Dscan.SliceM
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000

def movePool (c : Candidate) (p : PoolOffset) : PoolOffset :=
  { p with offset := 4*c.map.newCodeWords+(p.offset-4*c.map.oldCodeWords) }

theorem artifact_pools (c : Candidate) :
    c.artifact.poolOffsets = oldImage.toArtifact.poolOffsets.map (movePool c) := rfl

theorem old_pool_lower (p : PoolOffset) (member : p ∈ oldImage.toArtifact.poolOffsets) :
    4*4423 ≤ p.offset :=
  (SDscan.static 4).2.2.2.1 p member

theorem moved_extent {c : Candidate} (h : Facts c) (p : PoolOffset)
    (lower : 4*c.map.oldCodeWords ≤ p.offset)
    (upper : p.offset < 4*oldWords.size)
    (extent : p.offset+p.bytes ≤ 4*oldWords.size) :
    4*c.map.newCodeWords ≤ (movePool c p).offset ∧
    (movePool c p).offset < 4*c.words.size ∧
    (movePool c p).offset+p.bytes ≤ 4*c.words.size := by
  have length := suffix_length h
  have oldBound := h.oldBound
  have newBound := h.newBound
  dsimp only [movePool]
  omega

theorem moved_byte {c : Candidate} (h : Facts c) (p : PoolOffset)
    (lower : 4*c.map.oldCodeWords ≤ p.offset) (j : Nat) :
    (c.artifact.words[((movePool c p).offset+j)/4]?.getD 0).extractLsb'
        (8*(((movePool c p).offset+j)%4)) 8 =
      (oldImage.words[(p.offset+j)/4]?.getD 0).extractLsb'
        (8*((p.offset+j)%4)) 8 := by
  have word := suffix_word h ((p.offset-4*c.map.oldCodeWords+j)/4)
  have oldIndex : (p.offset+j)/4 =
      c.map.oldCodeWords+(p.offset-4*c.map.oldCodeWords+j)/4 := by omega
  have newIndex : ((movePool c p).offset+j)/4 =
      c.map.newCodeWords+(p.offset-4*c.map.oldCodeWords+j)/4 := by
    dsimp only [movePool]
    omega
  have sameLane : ((movePool c p).offset+j)%4 = (p.offset+j)%4 := by
    dsimp only [movePool]
    omega
  change (c.words.toList[((movePool c p).offset+j)/4]?.getD 0).extractLsb' _ _ = _
  rw [newIndex,sameLane,← word]
  have oldList : oldWords.toList = oldImage.words := by simp [oldWords]
  rw [oldList,← oldIndex]

theorem moved_pools {c : Candidate} (h : Facts c) :
    ∀ pair ∈ c.artifact.poolOffsets.zip lexerS3.constants,
      PoolBytes c.artifact pair.1 pair.2 := by
  intro pair member
  have original := member
  rw [artifact_pools,List.zip_map_left] at original
  obtain ⟨oldPair,oldMember,rfl⟩ := List.mem_map.mp original
  have oldPoolMember := (List.of_mem_zip oldMember).1
  have pool := SDscan.compatible 4
  have data := pool.2.2.2.2.2.2.1 oldPair oldMember
  obtain ⟨name,bytes,extent,align,offset,contents⟩ := data
  have lower : 4*c.map.oldCodeWords ≤ oldPair.1.offset := by
    rw [h.oldCode]
    exact old_pool_lower oldPair.1 oldPoolMember
  have size : oldImage.words.length = oldWords.size := by simp [oldWords]
  have newExtent : (movePool c oldPair.1).offset+(movePool c oldPair.1).bytes ≤
      4*c.artifact.words.length := by
    have length := suffix_length h
    have oldBound := h.oldBound
    have newBound := h.newBound
    change (movePool c oldPair.1).offset+oldPair.1.bytes ≤ 4*c.words.toList.length
    simp only [Array.length_toList]
    change 4*c.map.newCodeWords+(oldPair.1.offset-4*c.map.oldCodeWords)+oldPair.1.bytes ≤ _
    change oldPair.1.offset+oldPair.1.bytes ≤ 4*oldImage.words.length at extent
    rw [size] at extent
    omega
  have alignment := h.alignment _ member
  refine ⟨name,bytes,newExtent,alignment.1,alignment.2,?_⟩
  intro j bound
  exact (moved_byte h oldPair.1 lower j).trans (contents j bound)

theorem pool_placement {c : Candidate} (h : Facts c) :
    (∀ off ∈ c.artifact.poolOffsets,
      4*c.map.newCodeWords ≤ off.offset ∧ off.offset < 4*c.artifact.words.length ∧
      off.offset+off.bytes ≤ 4*c.artifact.words.length) ∧
    c.artifact.poolOffsets.Pairwise (fun a b =>
      a.offset+a.bytes ≤ b.offset ∨ b.offset+b.bytes ≤ a.offset) := by
  obtain ⟨_,_,_,_,laws⟩ := SDscan.static 4
  have size : oldImage.words.length = oldWords.size := by simp [oldWords]
  constructor
  · intro off member
    rw [artifact_pools] at member
    obtain ⟨old,oldMember,rfl⟩ := List.mem_map.mp member
    have lower : 4*c.map.oldCodeWords ≤ old.offset := by
      rw [h.oldCode]
      exact old_pool_lower old oldMember
    have bounds := laws.2.1 old oldMember
    change old.offset < 4*oldImage.words.length ∧ old.offset+old.bytes ≤ 4*oldImage.words.length at bounds
    rw [size] at bounds
    simpa only [Candidate.artifact,Layout.artifact,Array.length_toList,movePool] using
      moved_extent h old lower bounds.1 bounds.2
  · rw [artifact_pools]
    apply List.pairwise_map.mpr
    apply List.Pairwise.imp_of_mem (l := oldImage.toArtifact.poolOffsets) _ laws.2.2
    intro a b aMember bMember separate
    have aLower : 4*c.map.oldCodeWords ≤ a.offset := by
      rw [h.oldCode]
      exact old_pool_lower a aMember
    have bLower : 4*c.map.oldCodeWords ≤ b.offset := by
      rw [h.oldCode]
      exact old_pool_lower b bMember
    dsimp only [movePool]
    rcases separate with left | right
    · left; omega
    · right; omega

end Layout.Dscan.SliceM
