import SClean.SafetyShape

namespace SClean.SafetyFacts05
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact kernel write-schedule checks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk080 : SafetyShape.blockCheck 80 = true := by decide +kernel
theorem chunk081 : SafetyShape.blockCheck 81 = true := by decide +kernel
theorem chunk082 : SafetyShape.blockCheck 82 = true := by decide +kernel
theorem chunk083 : SafetyShape.blockCheck 83 = true := by decide +kernel
theorem chunk084 : SafetyShape.blockCheck 84 = true := by decide +kernel
theorem chunk085 : SafetyShape.blockCheck 85 = true := by decide +kernel
theorem chunk086 : SafetyShape.blockCheck 86 = true := by decide +kernel
theorem chunk087 : SafetyShape.blockCheck 87 = true := by decide +kernel
theorem chunk088 : SafetyShape.blockCheck 88 = true := by decide +kernel
theorem chunk089 : SafetyShape.blockCheck 89 = true := by decide +kernel
theorem chunk090 : SafetyShape.blockCheck 90 = true := by decide +kernel
theorem chunk091 : SafetyShape.blockCheck 91 = true := by decide +kernel
theorem chunk092 : SafetyShape.blockCheck 92 = true := by decide +kernel
theorem chunk093 : SafetyShape.blockCheck 93 = true := by decide +kernel
theorem chunk094 : SafetyShape.blockCheck 94 = true := by decide +kernel
theorem chunk095 : SafetyShape.blockCheck 95 = true := by decide +kernel

end SClean.SafetyFacts05
