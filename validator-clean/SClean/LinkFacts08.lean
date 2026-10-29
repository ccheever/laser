import SClean.Links

namespace SClean.LinkFacts08
-- @ref LLP 0002.003#34-producers — check each proposed origin chunk in the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk128 : Links.blockCheck 128 = true := by decide +kernel
theorem chunk129 : Links.blockCheck 129 = true := by decide +kernel
theorem chunk130 : Links.blockCheck 130 = true := by decide +kernel
theorem chunk131 : Links.blockCheck 131 = true := by decide +kernel
theorem chunk132 : Links.blockCheck 132 = true := by decide +kernel
theorem chunk133 : Links.blockCheck 133 = true := by decide +kernel
theorem chunk134 : Links.blockCheck 134 = true := by decide +kernel

end SClean.LinkFacts08
