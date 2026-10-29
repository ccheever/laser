import SClean.SafetyShape

namespace SClean.SafetyFacts08
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact kernel write-schedule checks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk128 : SafetyShape.blockCheck 128 = true := by decide +kernel
theorem chunk129 : SafetyShape.blockCheck 129 = true := by decide +kernel
theorem chunk130 : SafetyShape.blockCheck 130 = true := by decide +kernel
theorem chunk131 : SafetyShape.blockCheck 131 = true := by decide +kernel
theorem chunk132 : SafetyShape.blockCheck 132 = true := by decide +kernel
theorem chunk133 : SafetyShape.blockCheck 133 = true := by decide +kernel
theorem chunk134 : SafetyShape.blockCheck 134 = true := by decide +kernel
theorem chunk135 : SafetyShape.blockCheck 135 = true := by decide +kernel
theorem chunk136 : SafetyShape.blockCheck 136 = true := by decide +kernel
theorem chunk137 : SafetyShape.blockCheck 137 = true := by decide +kernel
theorem chunk138 : SafetyShape.blockCheck 138 = true := by decide +kernel
theorem chunk139 : SafetyShape.blockCheck 139 = true := by decide +kernel
theorem chunk140 : SafetyShape.blockCheck 140 = true := by decide +kernel

end SClean.SafetyFacts08
