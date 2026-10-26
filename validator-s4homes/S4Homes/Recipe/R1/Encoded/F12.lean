import S4Homes.Recipe.R1.EncodingProof

-- @ref LLP 0002.003#34-producers — kernel-check a bounded block of checked encodings.
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerInstructionChunk12 : List Arm64.Instr := lexerImage.intentions.drop 6144 |>.take 512
def lexerWordChunk12 : List (BitVec 32) := lexerImage.words.drop 6144 |>.take 512

theorem lexerEncoded12 : encodeInstructions lexerInstructionChunk12 = .ok lexerWordChunk12 := by
  snapshot_rfl

#print axioms lexerEncoded12
end Validator.Lower.FragmentV1.S4Homes.Recipe.R1
