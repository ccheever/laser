import SPromote.CanonicalPools
import SPromote.ShiftedBoundary

/-!
[inferred] Shrinking only the readonly image interval preserves region
compatibility; canonical pools remain inside the shifted source image.
-- @ref LLP 0002.003#118-s4-the-route — establish the shifted caller's metadata contract without assuming it.
-/
namespace SPromote.ShiftedCompatibility
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem compatible_symm (left right : Region) (compatible : left.Compatible right) : right.Compatible left := by
  rcases compatible with separate | image | image
  · exact Or.inl (by simpa only [Region.Disjoint,or_comm] using separate)
  · exact Or.inr (Or.inr image)
  · exact Or.inr (Or.inl image)

theorem common_member (p : Program) (a : EntryInput) (region : Region)
    (member : region ∈ ShiftedRegions.fixedRegions p a ++ poolRegions p a) : region ∈ entryRegions p a := by
  rw [ShiftedRegions.split]
  rcases List.mem_append.mp member with fixed | pool
  · exact List.mem_append_left _ fixed
  · exact List.mem_append_right _ (List.mem_cons_of_mem _ pool)

theorem classify (p : Program) (a : EntryInput) (region : Region) (member : region ∈ entryRegions p (ShiftedInput.source a)) :
    region = ShiftedRegions.image (ShiftedInput.source a) ∨ region ∈ ShiftedRegions.fixedRegions p a ++ poolRegions p a := by
  rw [ShiftedRegions.split,ShiftedRegions.shifted_fixedRegions,ShiftedRegions.shifted_pools] at member
  simp only [List.mem_append,List.mem_cons] at member
  rcases member with fixed | image | pool
  · exact Or.inr (List.mem_append_left _ fixed)
  · exact Or.inl image
  · exact Or.inr (List.mem_append_right _ pool)

theorem fixed_not_constant (p : Program) (a : EntryInput) (region : Region) (member : region ∈ ShiftedRegions.fixedRegions p a) : region.role ≠ .constant := by
  simp only [ShiftedRegions.fixedRegions,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl <;> intro impossible <;> cases impossible

theorem fixed_names (a : EntryInput) : (ShiftedRegions.fixedRegions lexerS3 a).all (fun region => region.name != "$image") = true := rfl

theorem constant_names : lexerS3.constants.all (fun pool => pool.name != "$image") = true := by decide +kernel

theorem common_name (a : EntryInput) (region : Region)
    (member : region ∈ ShiftedRegions.fixedRegions lexerS3 a ++ poolRegions lexerS3 a) : region.name ≠ "$image" := by
  rcases List.mem_append.mp member with fixed | pool
  · exact bne_iff_ne.mp (List.all_eq_true.mp (fixed_names a) region fixed)
  · obtain ⟨declaration,declMember,matched⟩ := List.mem_filterMap.mp pool
    have name := bne_iff_ne.mp (List.all_eq_true.mp constant_names declaration declMember)
    cases found : a.pools.find? (·.name == declaration.name) with
    | none => simp only [found,Option.map_none] at matched; contradiction
    | some placement =>
      have equal : (⟨declaration.name,.constant,placement.base,declaration.bytes.length,declaration.alignment,false⟩ : Region) = region :=
        Option.some.inj (by simpa only [found,Option.map_some] using matched)
      rw [←equal]
      exact name

theorem image_common (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory) (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target)
    (region : Region) (member : region ∈ ShiftedRegions.fixedRegions lexerS3 a ++ poolRegions lexerS3 a) :
    (ShiftedRegions.image (ShiftedInput.source a)).Compatible region := by
  have nowrap := ShiftedEntry.target_no_wrap a target entry
  have extent := ShiftedBoundary.extent a target entry
  have named := common_name a region member
  have different : ShiftedRegions.image a ≠ region := by
    intro equal
    exact named (congrArg Region.name equal).symm
  have compatible := contract.2.2.2.2.2.2.2.1 _ (ShiftedRegions.image_mem lexerS3 a) region (common_member lexerS3 a region member) different
  rcases compatible with separate | pool | reverse
  · apply Or.inl
    change a.imageBase.toNat+a.imageBytes ≤ region.base.toNat ∨ region.base.toNat+region.bytes ≤ a.imageBase.toNat at separate
    change (ShiftedInput.source a).imageBase.toNat+4*9045 ≤ region.base.toNat ∨ region.base.toNat+region.bytes ≤ (ShiftedInput.source a).imageBase.toNat
    rw [ShiftedInput.base_value a nowrap,extent] at *
    omega
  · have role : region.role = .constant := pool.2.2.1
    have poolMember : region ∈ poolRegions lexerS3 a := by
      rcases List.mem_append.mp member with fixed | poolMember
      · exact False.elim (fixed_not_constant lexerS3 a region fixed role)
      · exact poolMember
    have sourceMember : region ∈ poolRegions lexerS3 (ShiftedInput.source a) := by rw [ShiftedRegions.shifted_pools]; exact poolMember
    have bounds := CanonicalPools.region_bounds lexerS3 SInline.inlineRecipeImage.toArtifact (ShiftedInput.source a) (ShiftedEntry.state a target)
      (ShiftedEntry.artifact a target entry) CanonicalPools.lexer_unique region sourceMember
    exact Or.inr (Or.inl ⟨rfl,rfl,role,rfl,pool.2.2.2.2.1,bounds.1,bounds.2⟩)
  · exact False.elim (named reverse.1)

theorem pairs (a : EntryInput) (memory : Mem) (target : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory) (entry : ArtifactEntryFor lexerS3 promotedImage.toArtifact a target) :
    ∀ left ∈ entryRegions lexerS3 (ShiftedInput.source a), ∀ right ∈ entryRegions lexerS3 (ShiftedInput.source a), left ≠ right → left.Compatible right := by
  intro left leftMember right rightMember different
  rcases classify lexerS3 a left leftMember with rfl | leftCommon <;>
    rcases classify lexerS3 a right rightMember with rfl | rightCommon
  · exact False.elim (different rfl)
  · exact image_common a memory target contract entry right rightCommon
  · exact compatible_symm _ _ (image_common a memory target contract entry left leftCommon)
  · exact contract.2.2.2.2.2.2.2.1 left (common_member lexerS3 a left leftCommon) right (common_member lexerS3 a right rightCommon) different

#print axioms pairs
end SPromote.ShiftedCompatibility
