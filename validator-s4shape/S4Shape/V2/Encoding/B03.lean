import S4Shape.V2.Image
import Validator.Lower.FragmentV1Alloc.EncodingProof

-- @ref LLP 0002.003#34-producers — certify a bounded block of the unchanged checked encoder.
namespace S4Shape.V2.Encoding
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def instructions03 : List Arm64.Instr := shapeImage.intentions.drop 1536 |>.take 512
def words03 : List (BitVec 32) := shapeImage.words.drop 1536 |>.take 512

theorem encoded03 : encodeInstructions instructions03 = .ok words03 := by snapshot_rfl

#print axioms encoded03
end S4Shape.V2.Encoding
