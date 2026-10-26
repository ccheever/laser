import S4V2R.V2.Stage.EncodingProof

-- @ref LLP 0002.003#34-producers — staged checks on the literal V2 candidate.
namespace S4V2R.V2.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerInstructionChunk16 : List Arm64.Instr := lexerImage.intentions.drop 8192 |>.take 54
def lexerWordChunk16 : List (BitVec 32) := lexerImage.words.drop 8192 |>.take 54
theorem lexerEncoded16 : encodeInstructions lexerInstructionChunk16 = .ok lexerWordChunk16 := by
  snapshot_rfl
#print axioms lexerEncoded16
end S4V2R.V2.Stage
