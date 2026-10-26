import S4Shape.V2.Encoding
import S4Shape.V2.Compatibility
import Validator.Lower.FragmentV1Alloc.DecodeProof

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — every intended code word decodes and every image boundary is checked.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def thresholdBytes : List Byte := lexerS3.constants.flatMap (·.bytes)

theorem words_code_pool : shapeImage.words = shapeCodeWords ++ Encode.packWords thresholdBytes := by snapshot_rfl

theorem image_decode_prefix : decodePrefix shapeImage.words shapeImage.intentions := by
  rw [words_code_pool]
  exact decodePrefix_append shapeCodeWords (Encode.packWords thresholdBytes) shapeImage.intentions
    (encodeInstructions_decodePrefix _ _ shape_encoded)

theorem shape_fast_placement : FastPlacement lexerS3 shapeImage := by
  refine ⟨image_compatible_check,?_,image_bounds.2,?_,?_,image_bitmap,image_decode_prefix,?_,?_,image_pool_placement.1,?_,image_pool_placement.2⟩
  all_goals decide +kernel

theorem shape_placement_frozen : Encode.PlacementCheck lexerS3 shapeImage :=
  fastPlacement_check _ _ shape_fast_placement

theorem shape_placement : Encode.PlacementCheck shapeProgram shapeImage := by
  have frozen := shape_placement_frozen
  simpa only [Encode.PlacementCheck,Encode.CompatibleCheck,constants_eq,entry_eq] using frozen

theorem image_frame_bytes : shapeImage.frameBytes = 25904 := rfl

theorem image_frame_align : shapeImage.frameAlign = 16 := rfl

#print axioms shape_placement
#print axioms image_decode_prefix
#print axioms image_frame_bytes
end S4Shape.V2
