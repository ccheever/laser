import S4V2R.Lite.Stage.EncodingProof

-- @ref LLP 0002.003#34-producers — staged checks on the literal Lite candidate.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerInstructionChunk07 : List Arm64.Instr := lexerImage.intentions.drop 3584 |>.take 512
def lexerWordChunk07 : List (BitVec 32) := lexerImage.words.drop 3584 |>.take 512
theorem lexerEncoded07 : encodeInstructions lexerInstructionChunk07 = .ok lexerWordChunk07 := by
  snapshot_rfl
#print axioms lexerEncoded07
end S4V2R.Lite.Stage
