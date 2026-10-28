import SClean.SafetyShape

namespace SClean.SafetyFacts02
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact kernel write-schedule checks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk032 : SafetyShape.blockCheck 32 = true := by decide +kernel
theorem chunk033 : SafetyShape.blockCheck 33 = true := by decide +kernel
theorem chunk034 : SafetyShape.blockCheck 34 = true := by decide +kernel
theorem chunk035 : SafetyShape.blockCheck 35 = true := by decide +kernel
theorem chunk036 : SafetyShape.blockCheck 36 = true := by decide +kernel
theorem chunk037 : SafetyShape.blockCheck 37 = true := by decide +kernel
theorem chunk038 : SafetyShape.blockCheck 38 = true := by decide +kernel
theorem chunk039 : SafetyShape.blockCheck 39 = true := by decide +kernel
theorem chunk040 : SafetyShape.blockCheck 40 = true := by decide +kernel
theorem chunk041 : SafetyShape.blockCheck 41 = true := by decide +kernel
theorem chunk042 : SafetyShape.blockCheck 42 = true := by decide +kernel
theorem chunk043 : SafetyShape.blockCheck 43 = true := by decide +kernel
theorem chunk044 : SafetyShape.blockCheck 44 = true := by decide +kernel
theorem chunk045 : SafetyShape.blockCheck 45 = true := by decide +kernel
theorem chunk046 : SafetyShape.blockCheck 46 = true := by decide +kernel
theorem chunk047 : SafetyShape.blockCheck 47 = true := by decide +kernel

end SClean.SafetyFacts02
