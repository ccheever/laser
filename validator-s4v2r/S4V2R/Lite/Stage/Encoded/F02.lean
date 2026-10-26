import S4V2R.Lite.Stage.EncodingProof

-- @ref LLP 0002.003#34-producers — staged checks on the literal Lite candidate.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerInstructionChunk02 : List Arm64.Instr := lexerImage.intentions.drop 1024 |>.take 512
def lexerWordChunk02 : List (BitVec 32) := lexerImage.words.drop 1024 |>.take 512
theorem lexerEncoded02 : encodeInstructions lexerInstructionChunk02 = .ok lexerWordChunk02 := by
  snapshot_rfl
#print axioms lexerEncoded02
end S4V2R.Lite.Stage
