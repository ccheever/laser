import SClean.SafetyShape

namespace SClean.SafetyFacts03
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact kernel write-schedule checks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk048 : SafetyShape.blockCheck 48 = true := by decide +kernel
theorem chunk049 : SafetyShape.blockCheck 49 = true := by decide +kernel
theorem chunk050 : SafetyShape.blockCheck 50 = true := by decide +kernel
theorem chunk051 : SafetyShape.blockCheck 51 = true := by decide +kernel
theorem chunk052 : SafetyShape.blockCheck 52 = true := by decide +kernel
theorem chunk053 : SafetyShape.blockCheck 53 = true := by decide +kernel
theorem chunk054 : SafetyShape.blockCheck 54 = true := by decide +kernel
theorem chunk055 : SafetyShape.blockCheck 55 = true := by decide +kernel
theorem chunk056 : SafetyShape.blockCheck 56 = true := by decide +kernel
theorem chunk057 : SafetyShape.blockCheck 57 = true := by decide +kernel
theorem chunk058 : SafetyShape.blockCheck 58 = true := by decide +kernel
theorem chunk059 : SafetyShape.blockCheck 59 = true := by decide +kernel
theorem chunk060 : SafetyShape.blockCheck 60 = true := by decide +kernel
theorem chunk061 : SafetyShape.blockCheck 61 = true := by decide +kernel
theorem chunk062 : SafetyShape.blockCheck 62 = true := by decide +kernel
theorem chunk063 : SafetyShape.blockCheck 63 = true := by decide +kernel

end SClean.SafetyFacts03
