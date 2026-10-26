import S4Homes.Recipe.R1.EncodingProof

-- @ref LLP 0002.003#34-producers — kernel-check a bounded block of checked encodings.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerInstructionChunk19 : List Arm64.Instr := lexerImage.intentions.drop 9728 |>.take 218
def lexerWordChunk19 : List (BitVec 32) := lexerImage.words.drop 9728 |>.take 218

theorem lexerEncoded19 : encodeInstructions lexerInstructionChunk19 = .ok lexerWordChunk19 := by
  snapshot_rfl

#print axioms lexerEncoded19
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
