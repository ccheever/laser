import SInline.Stage.EncodingProof

-- @ref LLP 0002.003#34-producers — staged checks on the literal inline candidate.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerInstructionChunk14 : List Arm64.Instr := lexerImage.intentions.drop 7168 |>.take 512
def lexerWordChunk14 : List (BitVec 32) := lexerImage.words.drop 7168 |>.take 512
theorem lexerEncoded14 : encodeInstructions lexerInstructionChunk14 = .ok lexerWordChunk14 := by
  snapshot_rfl
#print axioms lexerEncoded14
end SInline.Stage
