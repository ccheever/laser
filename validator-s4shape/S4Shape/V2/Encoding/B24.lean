import S4Shape.V2.Image
import Validator.Lower.FragmentV1Alloc.EncodingProof

-- @ref LLP 0002.003#34-producers — certify a bounded block of the unchanged checked encoder.
namespace S4Shape.V2.Encoding
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def instructions24 : List Arm64.Instr := shapeImage.intentions.drop 12288 |>.take 512
def words24 : List (BitVec 32) := shapeImage.words.drop 12288 |>.take 512

theorem encoded24 : encodeInstructions instructions24 = .ok words24 := by snapshot_rfl

#print axioms encoded24
end S4Shape.V2.Encoding
