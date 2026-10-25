import Validator.Lower.FragmentV1Alloc.EncodingProof

-- @ref LLP 0002.003#34-producers — kernel-check a bounded block of checked encodings.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerInstructionChunk29 : List Arm64.Instr := lexerImage.intentions.drop 14848 |>.take 512
def lexerWordChunk29 : List (BitVec 32) := lexerImage.words.drop 14848 |>.take 512

theorem lexerEncoded29 : encodeInstructions lexerInstructionChunk29 = .ok lexerWordChunk29 := by
  snapshot_rfl

#print axioms lexerEncoded29
end Validator.Lower.FragmentV1Alloc
