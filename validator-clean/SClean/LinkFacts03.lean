import SClean.Links

namespace SClean.LinkFacts03
-- @ref LLP 0002.003#34-producers — check each proposed origin chunk in the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk048 : Links.blockCheck 48 = true := by decide +kernel
theorem chunk049 : Links.blockCheck 49 = true := by decide +kernel
theorem chunk050 : Links.blockCheck 50 = true := by decide +kernel
theorem chunk051 : Links.blockCheck 51 = true := by decide +kernel
theorem chunk052 : Links.blockCheck 52 = true := by decide +kernel
theorem chunk053 : Links.blockCheck 53 = true := by decide +kernel
theorem chunk054 : Links.blockCheck 54 = true := by decide +kernel
theorem chunk055 : Links.blockCheck 55 = true := by decide +kernel
theorem chunk056 : Links.blockCheck 56 = true := by decide +kernel
theorem chunk057 : Links.blockCheck 57 = true := by decide +kernel
theorem chunk058 : Links.blockCheck 58 = true := by decide +kernel
theorem chunk059 : Links.blockCheck 59 = true := by decide +kernel
theorem chunk060 : Links.blockCheck 60 = true := by decide +kernel
theorem chunk061 : Links.blockCheck 61 = true := by decide +kernel
theorem chunk062 : Links.blockCheck 62 = true := by decide +kernel
theorem chunk063 : Links.blockCheck 63 = true := by decide +kernel

end SClean.LinkFacts03
