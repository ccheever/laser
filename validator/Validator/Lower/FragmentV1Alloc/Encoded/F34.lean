import Validator.Lower.FragmentV1Alloc.EncodingProof

-- @ref LLP 0002.003#34-producers — kernel-check a bounded block of checked encodings.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerInstructionChunk34 : List Arm64.Instr := lexerImage.intentions.drop 17408 |>.take 299
def lexerWordChunk34 : List (BitVec 32) := lexerImage.words.drop 17408 |>.take 299

theorem lexerEncoded34 : encodeInstructions lexerInstructionChunk34 = .ok lexerWordChunk34 := by
  snapshot_rfl

#print axioms lexerEncoded34
end Validator.Lower.FragmentV1Alloc
