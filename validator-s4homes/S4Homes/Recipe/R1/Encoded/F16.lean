import S4Homes.Recipe.R1.EncodingProof

-- @ref LLP 0002.003#34-producers — kernel-check a bounded block of checked encodings.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerInstructionChunk16 : List Arm64.Instr := lexerImage.intentions.drop 8192 |>.take 512
def lexerWordChunk16 : List (BitVec 32) := lexerImage.words.drop 8192 |>.take 512

theorem lexerEncoded16 : encodeInstructions lexerInstructionChunk16 = .ok lexerWordChunk16 := by
  snapshot_rfl

#print axioms lexerEncoded16
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
