import SClean.Links

namespace SClean.LinkFacts01
-- @ref LLP 0002.003#34-producers — check each proposed origin chunk in the kernel.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk016 : Links.blockCheck 16 = true := by decide +kernel
theorem chunk017 : Links.blockCheck 17 = true := by decide +kernel
theorem chunk018 : Links.blockCheck 18 = true := by decide +kernel
theorem chunk019 : Links.blockCheck 19 = true := by decide +kernel
theorem chunk020 : Links.blockCheck 20 = true := by decide +kernel
theorem chunk021 : Links.blockCheck 21 = true := by decide +kernel
theorem chunk022 : Links.blockCheck 22 = true := by decide +kernel
theorem chunk023 : Links.blockCheck 23 = true := by decide +kernel
theorem chunk024 : Links.blockCheck 24 = true := by decide +kernel
theorem chunk025 : Links.blockCheck 25 = true := by decide +kernel
theorem chunk026 : Links.blockCheck 26 = true := by decide +kernel
theorem chunk027 : Links.blockCheck 27 = true := by decide +kernel
theorem chunk028 : Links.blockCheck 28 = true := by decide +kernel
theorem chunk029 : Links.blockCheck 29 = true := by decide +kernel
theorem chunk030 : Links.blockCheck 30 = true := by decide +kernel
theorem chunk031 : Links.blockCheck 31 = true := by decide +kernel

end SClean.LinkFacts01
