import SPromote.PrefixAssembly
import Validator.S3.Source

/-!
[inferred] Static placement and canonical pool compatibility for the exact
promotion-only artifact. This includes every word and padding byte; it is
independent of the still-separate execution refinement obligation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — certify the concrete candidate's complete artifact boundary.
-/
namespace SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem promoted_fast_placement : FastPlacement lexerS3 promotedImage := by
  refine ⟨?_,?_,?_,?_,?_,?_,PrefixAssembly.image_decodePrefix,?_,?_,?_,?_,?_⟩
  all_goals decide +kernel

theorem promoted_placement : ImagePlacement lexerS3 promotedImage :=
  Encode.placementCheck_sound lexerS3 promotedImage
    (fastPlacement_check lexerS3 promotedImage promoted_fast_placement)

theorem promoted_compatible : FragmentV1Machine.Compatible promotedImage.toArtifact lexerS3 :=
  promoted_placement.1

theorem promoted_coverage : FragmentV1Machine.Coverage lexerS3 promotedImage.toArtifact :=
  FragmentV1Machine.universal_coverage promotedImage.toArtifact promoted_compatible

#print axioms promoted_placement
#print axioms promoted_coverage
end SPromote
