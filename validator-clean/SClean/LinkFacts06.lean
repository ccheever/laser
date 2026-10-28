import SClean.Links

namespace SClean.LinkFacts06
-- @ref LLP 0002.003#34-producers — check each proposed origin chunk in the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk096 : Links.blockCheck 96 = true := by decide +kernel
theorem chunk097 : Links.blockCheck 97 = true := by decide +kernel
theorem chunk098 : Links.blockCheck 98 = true := by decide +kernel
theorem chunk099 : Links.blockCheck 99 = true := by decide +kernel
theorem chunk100 : Links.blockCheck 100 = true := by decide +kernel
theorem chunk101 : Links.blockCheck 101 = true := by decide +kernel
theorem chunk102 : Links.blockCheck 102 = true := by decide +kernel
theorem chunk103 : Links.blockCheck 103 = true := by decide +kernel
theorem chunk104 : Links.blockCheck 104 = true := by decide +kernel
theorem chunk105 : Links.blockCheck 105 = true := by decide +kernel
theorem chunk106 : Links.blockCheck 106 = true := by decide +kernel
theorem chunk107 : Links.blockCheck 107 = true := by decide +kernel
theorem chunk108 : Links.blockCheck 108 = true := by decide +kernel
theorem chunk109 : Links.blockCheck 109 = true := by decide +kernel
theorem chunk110 : Links.blockCheck 110 = true := by decide +kernel
theorem chunk111 : Links.blockCheck 111 = true := by decide +kernel

end SClean.LinkFacts06
