import SInline.Stage.EncodingProof

-- @ref LLP 0002.003#34-producers — staged checks on the literal inline candidate.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerInstructionChunk17 : List Arm64.Instr := lexerImage.intentions.drop 8704 |>.take 512
def lexerWordChunk17 : List (BitVec 32) := (lexerImage.words.take 8967).drop 8704 |>.take 512
theorem lexerEncoded17 : encodeInstructions lexerInstructionChunk17 = .ok lexerWordChunk17 := by
  snapshot_rfl
#print axioms lexerEncoded17
end SInline.Stage
