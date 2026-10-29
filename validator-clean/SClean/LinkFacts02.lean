import SClean.Links

namespace SClean.LinkFacts02
-- @ref LLP 0002.003#34-producers — check each proposed origin chunk in the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk032 : Links.blockCheck 32 = true := by decide +kernel
theorem chunk033 : Links.blockCheck 33 = true := by decide +kernel
theorem chunk034 : Links.blockCheck 34 = true := by decide +kernel
theorem chunk035 : Links.blockCheck 35 = true := by decide +kernel
theorem chunk036 : Links.blockCheck 36 = true := by decide +kernel
theorem chunk037 : Links.blockCheck 37 = true := by decide +kernel
theorem chunk038 : Links.blockCheck 38 = true := by decide +kernel
theorem chunk039 : Links.blockCheck 39 = true := by decide +kernel
theorem chunk040 : Links.blockCheck 40 = true := by decide +kernel
theorem chunk041 : Links.blockCheck 41 = true := by decide +kernel
theorem chunk042 : Links.blockCheck 42 = true := by decide +kernel
theorem chunk043 : Links.blockCheck 43 = true := by decide +kernel
theorem chunk044 : Links.blockCheck 44 = true := by decide +kernel
theorem chunk045 : Links.blockCheck 45 = true := by decide +kernel
theorem chunk046 : Links.blockCheck 46 = true := by decide +kernel
theorem chunk047 : Links.blockCheck 47 = true := by decide +kernel

end SClean.LinkFacts02
