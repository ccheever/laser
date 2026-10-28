import SClean.Links

namespace SClean.LinkFacts00
-- @ref LLP 0002.003#34-producers — check each proposed origin chunk in the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem initial : Links.initialCheck = true := by decide +kernel
theorem chunk000 : Links.blockCheck 0 = true := by decide +kernel
theorem chunk001 : Links.blockCheck 1 = true := by decide +kernel
theorem chunk002 : Links.blockCheck 2 = true := by decide +kernel
theorem chunk003 : Links.blockCheck 3 = true := by decide +kernel
theorem chunk004 : Links.blockCheck 4 = true := by decide +kernel
theorem chunk005 : Links.blockCheck 5 = true := by decide +kernel
theorem chunk006 : Links.blockCheck 6 = true := by decide +kernel
theorem chunk007 : Links.blockCheck 7 = true := by decide +kernel
theorem chunk008 : Links.blockCheck 8 = true := by decide +kernel
theorem chunk009 : Links.blockCheck 9 = true := by decide +kernel
theorem chunk010 : Links.blockCheck 10 = true := by decide +kernel
theorem chunk011 : Links.blockCheck 11 = true := by decide +kernel
theorem chunk012 : Links.blockCheck 12 = true := by decide +kernel
theorem chunk013 : Links.blockCheck 13 = true := by decide +kernel
theorem chunk014 : Links.blockCheck 14 = true := by decide +kernel
theorem chunk015 : Links.blockCheck 15 = true := by decide +kernel

end SClean.LinkFacts00
