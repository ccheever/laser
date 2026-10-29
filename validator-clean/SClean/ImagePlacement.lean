import SClean.DecodeAssembly
import Validator.S3.Source

namespace SClean
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
-- @ref LLP 0002.003#34-producers — bounded kernel checks, not producer assertions.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem clean_fast_placement : FastPlacement lexerS3 cleanImage := by
  refine ⟨?_,?_,?_,?_,?_,?_,DecodeAssembly.image_decodePrefix,?_,?_,?_,?_,?_⟩
  all_goals decide +kernel

theorem clean_placement : ImagePlacement lexerS3 cleanImage :=
  Encode.placementCheck_sound lexerS3 cleanImage (fastPlacement_check lexerS3 cleanImage clean_fast_placement)

theorem clean_compatible : FragmentV1Machine.Compatible cleanImage.toArtifact lexerS3 := clean_placement.1

theorem clean_coverage : FragmentV1Machine.Coverage lexerS3 cleanImage.toArtifact :=
  FragmentV1Machine.universal_coverage cleanImage.toArtifact clean_compatible

#print axioms clean_placement
#print axioms clean_coverage
end SClean
