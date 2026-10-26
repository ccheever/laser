import S4Shape.Program

-- @ref LLP 0002.003#115-for-ccheever — a changed deployment must not silently change the frozen specification.
namespace S4Shape
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc

/-- The canonical one-program package cannot describe the added table pools. -/
theorem incompatible_frozen (image : Image)
    (hv : FragmentV1Machine.Compatible image.toArtifact shapeProgram) :
    ¬ FragmentV1Machine.Compatible image.toArtifact lexerS3 := by
  intro hf
  have vnames := hv.2.2.2.2.2.1
  have fnames := hf.2.2.2.2.2.1
  rw [shape_pool_names] at vnames
  rw [frozen_pool_names] at fnames
  have impossible := vnames.symm.trans fnames
  cases impossible

/-- Successful S3 compilation fixes V's full pool list. This is an obstruction,
not a missing refinement argument or a conditional lexical-correctness result. -/
theorem compiled_not_refines_frozen (image : Image)
    (compiled : compiler.compile shapeProgram = .ok image) :
    ¬ Refines lexerS3 image.toArtifact := by
  obtain ⟨candidate, hc⟩ := placementSound.2 shapeProgram image compiled
  have compatible := (placementSound.1 shapeProgram candidate image hc).2.2.2.1
  exact fun headline => incompatible_frozen image compatible headline.2.1

#print axioms incompatible_frozen
#print axioms compiled_not_refines_frozen
end S4Shape
