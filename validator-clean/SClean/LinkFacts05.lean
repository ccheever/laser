import SClean.Links

namespace SClean.LinkFacts05
-- @ref LLP 0002.003#34-producers — check each proposed origin chunk in the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk080 : Links.blockCheck 80 = true := by decide +kernel
theorem chunk081 : Links.blockCheck 81 = true := by decide +kernel
theorem chunk082 : Links.blockCheck 82 = true := by decide +kernel
theorem chunk083 : Links.blockCheck 83 = true := by decide +kernel
theorem chunk084 : Links.blockCheck 84 = true := by decide +kernel
theorem chunk085 : Links.blockCheck 85 = true := by decide +kernel
theorem chunk086 : Links.blockCheck 86 = true := by decide +kernel
theorem chunk087 : Links.blockCheck 87 = true := by decide +kernel
theorem chunk088 : Links.blockCheck 88 = true := by decide +kernel
theorem chunk089 : Links.blockCheck 89 = true := by decide +kernel
theorem chunk090 : Links.blockCheck 90 = true := by decide +kernel
theorem chunk091 : Links.blockCheck 91 = true := by decide +kernel
theorem chunk092 : Links.blockCheck 92 = true := by decide +kernel
theorem chunk093 : Links.blockCheck 93 = true := by decide +kernel
theorem chunk094 : Links.blockCheck 94 = true := by decide +kernel
theorem chunk095 : Links.blockCheck 95 = true := by decide +kernel

end SClean.LinkFacts05
