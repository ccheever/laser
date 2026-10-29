import SClean.Demand

namespace SClean.DemandFacts01
-- @ref LLP 0002.003#34-producers — kernel-check actual source effects and return-matched edges.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk016 : Demand.blockCheck 16 = true := by decide +kernel
theorem chunk017 : Demand.blockCheck 17 = true := by decide +kernel
theorem chunk018 : Demand.blockCheck 18 = true := by decide +kernel
theorem chunk019 : Demand.blockCheck 19 = true := by decide +kernel
theorem chunk020 : Demand.blockCheck 20 = true := by decide +kernel
theorem chunk021 : Demand.blockCheck 21 = true := by decide +kernel
theorem chunk022 : Demand.blockCheck 22 = true := by decide +kernel
theorem chunk023 : Demand.blockCheck 23 = true := by decide +kernel
theorem chunk024 : Demand.blockCheck 24 = true := by decide +kernel
theorem chunk025 : Demand.blockCheck 25 = true := by decide +kernel
theorem chunk026 : Demand.blockCheck 26 = true := by decide +kernel
theorem chunk027 : Demand.blockCheck 27 = true := by decide +kernel
theorem chunk028 : Demand.blockCheck 28 = true := by decide +kernel
theorem chunk029 : Demand.blockCheck 29 = true := by decide +kernel
theorem chunk030 : Demand.blockCheck 30 = true := by decide +kernel
theorem chunk031 : Demand.blockCheck 31 = true := by decide +kernel

end SClean.DemandFacts01
