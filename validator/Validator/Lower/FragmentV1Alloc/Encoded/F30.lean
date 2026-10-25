import Validator.Lower.FragmentV1Alloc.EncodingProof

-- @ref LLP 0002.003#34-producers — kernel-check a bounded block of checked encodings.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerInstructionChunk30 : List Arm64.Instr := lexerImage.intentions.drop 15360 |>.take 512
def lexerWordChunk30 : List (BitVec 32) := lexerImage.words.drop 15360 |>.take 512

theorem lexerEncoded30 : encodeInstructions lexerInstructionChunk30 = .ok lexerWordChunk30 := by
  snapshot_rfl

#print axioms lexerEncoded30
end Validator.Lower.FragmentV1Alloc
