import SClean.SafetyShape

namespace SClean.SafetyFacts01
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact kernel write-schedule checks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk016 : SafetyShape.blockCheck 16 = true := by decide +kernel
theorem chunk017 : SafetyShape.blockCheck 17 = true := by decide +kernel
theorem chunk018 : SafetyShape.blockCheck 18 = true := by decide +kernel
theorem chunk019 : SafetyShape.blockCheck 19 = true := by decide +kernel
theorem chunk020 : SafetyShape.blockCheck 20 = true := by decide +kernel
theorem chunk021 : SafetyShape.blockCheck 21 = true := by decide +kernel
theorem chunk022 : SafetyShape.blockCheck 22 = true := by decide +kernel
theorem chunk023 : SafetyShape.blockCheck 23 = true := by decide +kernel
theorem chunk024 : SafetyShape.blockCheck 24 = true := by decide +kernel
theorem chunk025 : SafetyShape.blockCheck 25 = true := by decide +kernel
theorem chunk026 : SafetyShape.blockCheck 26 = true := by decide +kernel
theorem chunk027 : SafetyShape.blockCheck 27 = true := by decide +kernel
theorem chunk028 : SafetyShape.blockCheck 28 = true := by decide +kernel
theorem chunk029 : SafetyShape.blockCheck 29 = true := by decide +kernel
theorem chunk030 : SafetyShape.blockCheck 30 = true := by decide +kernel
theorem chunk031 : SafetyShape.blockCheck 31 = true := by decide +kernel

end SClean.SafetyFacts01
