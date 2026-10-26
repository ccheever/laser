import S4Homes.Recipe.R1.EncodingProof

-- @ref LLP 0002.003#34-producers — kernel-check a bounded block of checked encodings.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerInstructionChunk10 : List Arm64.Instr := lexerImage.intentions.drop 5120 |>.take 512
def lexerWordChunk10 : List (BitVec 32) := lexerImage.words.drop 5120 |>.take 512

theorem lexerEncoded10 : encodeInstructions lexerInstructionChunk10 = .ok lexerWordChunk10 := by
  snapshot_rfl

#print axioms lexerEncoded10
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
