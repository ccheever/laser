import SClean.Links

namespace SClean.LinkFacts04
-- @ref LLP 0002.003#34-producers — check each proposed origin chunk in the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk064 : Links.blockCheck 64 = true := by decide +kernel
theorem chunk065 : Links.blockCheck 65 = true := by decide +kernel
theorem chunk066 : Links.blockCheck 66 = true := by decide +kernel
theorem chunk067 : Links.blockCheck 67 = true := by decide +kernel
theorem chunk068 : Links.blockCheck 68 = true := by decide +kernel
theorem chunk069 : Links.blockCheck 69 = true := by decide +kernel
theorem chunk070 : Links.blockCheck 70 = true := by decide +kernel
theorem chunk071 : Links.blockCheck 71 = true := by decide +kernel
theorem chunk072 : Links.blockCheck 72 = true := by decide +kernel
theorem chunk073 : Links.blockCheck 73 = true := by decide +kernel
theorem chunk074 : Links.blockCheck 74 = true := by decide +kernel
theorem chunk075 : Links.blockCheck 75 = true := by decide +kernel
theorem chunk076 : Links.blockCheck 76 = true := by decide +kernel
theorem chunk077 : Links.blockCheck 77 = true := by decide +kernel
theorem chunk078 : Links.blockCheck 78 = true := by decide +kernel
theorem chunk079 : Links.blockCheck 79 = true := by decide +kernel

end SClean.LinkFacts04
