import Validator.Lower.Contract
import Validator.Lower.Instructions

/-!
[observed] The decoded image has no SP-based memory instruction (the theorem below).
[inferred] The reserved stack region
in Entry is unused by this image, including temporary storage.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — explicit unused-stack boundary.
-/
namespace Validator.Lower
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000

def stackFree : Arm64.Instr → Bool
  | .memory _ _ _ rn (.offset _) => rn != 31
  | .addSub _ _ _ rd rn (.imm _) => rd != 31 && rn != 31 || rd == 31 && rn != 31
  | .addSub _ _ _ _ _ (.shifted ..) => true
  | .logical .. | .moveWide .. | .bitfield .. | .bit .. | .branch .. | .branchCond .. |
    .branchReg .. | .vecMovi .. | .vecCompare .. | .vecLogical .. | .vecShrn .. | .vecToGP .. => true
  | _ => false

theorem image_no_stack_address : IdentImage.intended.all stackFree = true := by decide

#print axioms image_no_stack_address
end Validator.Lower
