import SClean.SafetyShape

namespace SClean.SafetyFacts07
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact kernel write-schedule checks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk112 : SafetyShape.blockCheck 112 = true := by decide +kernel
theorem chunk113 : SafetyShape.blockCheck 113 = true := by decide +kernel
theorem chunk114 : SafetyShape.blockCheck 114 = true := by decide +kernel
theorem chunk115 : SafetyShape.blockCheck 115 = true := by decide +kernel
theorem chunk116 : SafetyShape.blockCheck 116 = true := by decide +kernel
theorem chunk117 : SafetyShape.blockCheck 117 = true := by decide +kernel
theorem chunk118 : SafetyShape.blockCheck 118 = true := by decide +kernel
theorem chunk119 : SafetyShape.blockCheck 119 = true := by decide +kernel
theorem chunk120 : SafetyShape.blockCheck 120 = true := by decide +kernel
theorem chunk121 : SafetyShape.blockCheck 121 = true := by decide +kernel
theorem chunk122 : SafetyShape.blockCheck 122 = true := by decide +kernel
theorem chunk123 : SafetyShape.blockCheck 123 = true := by decide +kernel
theorem chunk124 : SafetyShape.blockCheck 124 = true := by decide +kernel
theorem chunk125 : SafetyShape.blockCheck 125 = true := by decide +kernel
theorem chunk126 : SafetyShape.blockCheck 126 = true := by decide +kernel
theorem chunk127 : SafetyShape.blockCheck 127 = true := by decide +kernel

end SClean.SafetyFacts07
