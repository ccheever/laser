import SClean.Links

namespace SClean.LinkFacts07
-- @ref LLP 0002.003#34-producers — check each proposed origin chunk in the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk112 : Links.blockCheck 112 = true := by decide +kernel
theorem chunk113 : Links.blockCheck 113 = true := by decide +kernel
theorem chunk114 : Links.blockCheck 114 = true := by decide +kernel
theorem chunk115 : Links.blockCheck 115 = true := by decide +kernel
theorem chunk116 : Links.blockCheck 116 = true := by decide +kernel
theorem chunk117 : Links.blockCheck 117 = true := by decide +kernel
theorem chunk118 : Links.blockCheck 118 = true := by decide +kernel
theorem chunk119 : Links.blockCheck 119 = true := by decide +kernel
theorem chunk120 : Links.blockCheck 120 = true := by decide +kernel
theorem chunk121 : Links.blockCheck 121 = true := by decide +kernel
theorem chunk122 : Links.blockCheck 122 = true := by decide +kernel
theorem chunk123 : Links.blockCheck 123 = true := by decide +kernel
theorem chunk124 : Links.blockCheck 124 = true := by decide +kernel
theorem chunk125 : Links.blockCheck 125 = true := by decide +kernel
theorem chunk126 : Links.blockCheck 126 = true := by decide +kernel
theorem chunk127 : Links.blockCheck 127 = true := by decide +kernel

end SClean.LinkFacts07
