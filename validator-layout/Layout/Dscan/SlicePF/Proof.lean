import Layout.Dscan.SlicePF.Prefix
import Layout.Dscan.SlicePF.Placement
import Layout.Dscan.SlicePF.Access

/-! [inferred] The exact frozen P-frame slice, including initialized LR restores.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — reuse actual old safety and checked direct operands.
-/
namespace Layout.Dscan.SlicePF
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem proof : AccessSlice true := by
  intro c checked e p run typing k before s i reached decoded direct
  have forms := current_check run checked k before s i reached decoded
  have frameFacts := prefix_frame run typing checked k (by omega) s reached
  simp only [instructionCheck,Bool.and_eq_true] at forms
  apply direct_access p (typing.env k) s i (placement p checked) frameFacts.1
    frameFacts.2 direct forms.2.2
  intro event member
  exact run.dataSafe.2 k before s reached i decoded event member

#print axioms proof
end Layout.Dscan.SlicePF
