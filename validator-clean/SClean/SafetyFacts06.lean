import SClean.SafetyShape

namespace SClean.SafetyFacts06
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact kernel write-schedule checks.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk096 : SafetyShape.blockCheck 96 = true := by decide +kernel
theorem chunk097 : SafetyShape.blockCheck 97 = true := by decide +kernel
theorem chunk098 : SafetyShape.blockCheck 98 = true := by decide +kernel
theorem chunk099 : SafetyShape.blockCheck 99 = true := by decide +kernel
theorem chunk100 : SafetyShape.blockCheck 100 = true := by decide +kernel
theorem chunk101 : SafetyShape.blockCheck 101 = true := by decide +kernel
theorem chunk102 : SafetyShape.blockCheck 102 = true := by decide +kernel
theorem chunk103 : SafetyShape.blockCheck 103 = true := by decide +kernel
theorem chunk104 : SafetyShape.blockCheck 104 = true := by decide +kernel
theorem chunk105 : SafetyShape.blockCheck 105 = true := by decide +kernel
theorem chunk106 : SafetyShape.blockCheck 106 = true := by decide +kernel
theorem chunk107 : SafetyShape.blockCheck 107 = true := by decide +kernel
theorem chunk108 : SafetyShape.blockCheck 108 = true := by decide +kernel
theorem chunk109 : SafetyShape.blockCheck 109 = true := by decide +kernel
theorem chunk110 : SafetyShape.blockCheck 110 = true := by decide +kernel
theorem chunk111 : SafetyShape.blockCheck 111 = true := by decide +kernel

end SClean.SafetyFacts06
