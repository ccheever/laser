import S4V2R.Lite.Stage.EncodingProof

-- @ref LLP 0002.003#34-producers — staged checks on the literal Lite candidate.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerInstructionChunk18 : List Arm64.Instr := lexerImage.intentions.drop 9216 |>.take 429
def lexerWordChunk18 : List (BitVec 32) := lexerImage.words.drop 9216 |>.take 429
theorem lexerEncoded18 : encodeInstructions lexerInstructionChunk18 = .ok lexerWordChunk18 := by
  snapshot_rfl
#print axioms lexerEncoded18
end S4V2R.Lite.Stage
