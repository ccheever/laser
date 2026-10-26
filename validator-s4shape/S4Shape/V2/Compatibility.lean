import S4Shape.V2.Image
import S4Shape.V2.Boundary
import Validator.Lower.FragmentV1Alloc.PlacementProof

/-!
[observed] Canonical metadata and universal coverage can be proved directly on
the quoted image, without assuming successful compilation or source execution.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — keep compatibility and nonvacuity as positive public conjuncts.
-/
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem image_compatible_check : Encode.CompatibleCheck lexerS3 shapeImage := by decide +kernel

theorem image_bitmap : bitmapPrefix shapeImage.codeWords 0 shapeImage.codeBitmap := by decide +kernel

theorem image_bounds : 0 < shapeImage.codeWords ∧ shapeImage.codeWords ≤ shapeImage.words.length := by decide +kernel

theorem image_pool_placement :
    (∀ pool ∈ shapeImage.poolOffsets, 4*shapeImage.codeWords ≤ pool.offset) ∧
      Encode.PlacementLawsCheck shapeImage := by decide +kernel

theorem image_placement_laws : FragmentV1Machine.PlacementLaws shapeImage.toArtifact shapeImage.codeWords := by
  refine ⟨image_bounds.1,image_bounds.2,?_,?_,image_pool_placement.2.2.2⟩
  · intro j bound
    simpa using bitmapPrefix_get shapeImage.codeWords 0 shapeImage.codeBitmap image_bitmap j
      (by rw [image_compatible_check.2.2.1]; exact bound)
  · intro pool member
    exact ⟨image_pool_placement.1 pool member,image_pool_placement.2.2.1 pool member⟩

theorem shape_compatible : FragmentV1Machine.Compatible shapeImage.toArtifact lexerS3 := by
  rcases image_compatible_check with ⟨nonempty,bound,bitmap,aligned,entry,names,pools⟩
  refine ⟨nonempty,bound,bitmap,aligned,entry,names,?_,shapeImage.codeWords,image_placement_laws⟩
  intro pair member
  obtain ⟨name,bytes,extent,alignment,offset,data⟩ := pools pair member
  exact ⟨name,bytes,extent,alignment,offset,fun j hj => data ⟨j,hj⟩⟩

theorem shape_coverage : FragmentV1Machine.Coverage lexerS3 shapeImage.toArtifact :=
  FragmentV1Machine.universal_coverage _ shape_compatible

theorem variant_coverage : FragmentV1Machine.Coverage shapeProgram shapeImage.toArtifact :=
  coverage_of_compatible _ shape_compatible

#print axioms shape_compatible
#print axioms shape_coverage
#print axioms variant_coverage
end S4Shape.V2
