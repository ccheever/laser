import S4Homes.Recipe.R1.Encoded
import Validator.Lower.FragmentV1Alloc.DecodeProof

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — certify every word, boundary and pool of the concrete image.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem lexerImage_words_code_pool :
    lexerImage.words = lexerCodeWords ++ Encode.packWords lexerPools.bytes := by
  snapshot_rfl

theorem lexer_decodePrefix : decodePrefix lexerImage.words lexerImage.intentions := by
  rewrite [lexerImage_words_code_pool]
  exact decodePrefix_append lexerCodeWords (Encode.packWords lexerPools.bytes) lexerImage.intentions
    (encodeInstructions_decodePrefix lexerImage.intentions lexerCodeWords lexer_encoded)

theorem lexer_fastPlacement : FastPlacement lexerS3 lexerImage := by
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_, lexer_decodePrefix, ?_, ?_, ?_, ?_, ?_⟩
  all_goals decide +kernel

theorem lexer_placement : Encode.PlacementCheck lexerS3 lexerImage :=
  fastPlacement_check lexerS3 lexerImage lexer_fastPlacement

#print axioms lexer_fastPlacement
#print axioms lexer_placement
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
