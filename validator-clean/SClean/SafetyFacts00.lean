import SClean.SafetyShape

namespace SClean.SafetyFacts00
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact kernel write-schedule checks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk000 : SafetyShape.blockCheck 0 = true := by decide +kernel
theorem chunk001 : SafetyShape.blockCheck 1 = true := by decide +kernel
theorem chunk002 : SafetyShape.blockCheck 2 = true := by decide +kernel
theorem chunk003 : SafetyShape.blockCheck 3 = true := by decide +kernel
theorem chunk004 : SafetyShape.blockCheck 4 = true := by decide +kernel
theorem chunk005 : SafetyShape.blockCheck 5 = true := by decide +kernel
theorem chunk006 : SafetyShape.blockCheck 6 = true := by decide +kernel
theorem chunk007 : SafetyShape.blockCheck 7 = true := by decide +kernel
theorem chunk008 : SafetyShape.blockCheck 8 = true := by decide +kernel
theorem chunk009 : SafetyShape.blockCheck 9 = true := by decide +kernel
theorem chunk010 : SafetyShape.blockCheck 10 = true := by decide +kernel
theorem chunk011 : SafetyShape.blockCheck 11 = true := by decide +kernel
theorem chunk012 : SafetyShape.blockCheck 12 = true := by decide +kernel
theorem chunk013 : SafetyShape.blockCheck 13 = true := by decide +kernel
theorem chunk014 : SafetyShape.blockCheck 14 = true := by decide +kernel
theorem chunk015 : SafetyShape.blockCheck 15 = true := by decide +kernel

end SClean.SafetyFacts00
