import SClean.SafetyShape

namespace SClean.SafetyFacts04
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact kernel write-schedule checks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk064 : SafetyShape.blockCheck 64 = true := by decide +kernel
theorem chunk065 : SafetyShape.blockCheck 65 = true := by decide +kernel
theorem chunk066 : SafetyShape.blockCheck 66 = true := by decide +kernel
theorem chunk067 : SafetyShape.blockCheck 67 = true := by decide +kernel
theorem chunk068 : SafetyShape.blockCheck 68 = true := by decide +kernel
theorem chunk069 : SafetyShape.blockCheck 69 = true := by decide +kernel
theorem chunk070 : SafetyShape.blockCheck 70 = true := by decide +kernel
theorem chunk071 : SafetyShape.blockCheck 71 = true := by decide +kernel
theorem chunk072 : SafetyShape.blockCheck 72 = true := by decide +kernel
theorem chunk073 : SafetyShape.blockCheck 73 = true := by decide +kernel
theorem chunk074 : SafetyShape.blockCheck 74 = true := by decide +kernel
theorem chunk075 : SafetyShape.blockCheck 75 = true := by decide +kernel
theorem chunk076 : SafetyShape.blockCheck 76 = true := by decide +kernel
theorem chunk077 : SafetyShape.blockCheck 77 = true := by decide +kernel
theorem chunk078 : SafetyShape.blockCheck 78 = true := by decide +kernel
theorem chunk079 : SafetyShape.blockCheck 79 = true := by decide +kernel

end SClean.SafetyFacts04
