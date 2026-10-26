import S4Shape.V2.Image
import Validator.Lower.FragmentV1Alloc.EncodingProof

-- @ref LLP 0002.003#34-producers — certify a bounded block of the unchanged checked encoder.
namespace S4Shape.V2.Encoding
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def instructions20 : List Arm64.Instr := shapeImage.intentions.drop 10240 |>.take 512
def words20 : List (BitVec 32) := shapeImage.words.drop 10240 |>.take 512

theorem encoded20 : encodeInstructions instructions20 = .ok words20 := by snapshot_rfl

#print axioms encoded20
end S4Shape.V2.Encoding
