import STune.DecodeAssembly
import Validator.S3.Source

/-! [inferred] Static placement includes the non-code gap and original pools.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — code bitmap, decoder, reserved state, and complete extent are checked.
-/
namespace STune
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem tuned_fast_placement : FastPlacement lexerS3 tunedImage := by
  refine ⟨?_,?_,?_,?_,?_,?_,DecodeAssembly.image_decodePrefix,?_,?_,?_,?_,?_⟩
  all_goals decide +kernel

theorem tuned_placement : ImagePlacement lexerS3 tunedImage :=
  Encode.placementCheck_sound lexerS3 tunedImage
    (fastPlacement_check lexerS3 tunedImage tuned_fast_placement)

theorem tuned_compatible : FragmentV1Machine.Compatible tunedImage.toArtifact lexerS3 := tuned_placement.1

theorem tuned_coverage : FragmentV1Machine.Coverage lexerS3 tunedImage.toArtifact :=
  FragmentV1Machine.universal_coverage tunedImage.toArtifact tuned_compatible

#print axioms tuned_placement
#print axioms tuned_coverage
end STune
