import SClean.Demand

namespace SClean.DemandFacts03
-- @ref LLP 0002.003#34-producers — kernel-check actual source effects and return-matched edges.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk048 : Demand.blockCheck 48 = true := by decide +kernel
theorem chunk049 : Demand.blockCheck 49 = true := by decide +kernel
theorem chunk050 : Demand.blockCheck 50 = true := by decide +kernel
theorem chunk051 : Demand.blockCheck 51 = true := by decide +kernel
theorem chunk052 : Demand.blockCheck 52 = true := by decide +kernel
theorem chunk053 : Demand.blockCheck 53 = true := by decide +kernel
theorem chunk054 : Demand.blockCheck 54 = true := by decide +kernel
theorem chunk055 : Demand.blockCheck 55 = true := by decide +kernel
theorem chunk056 : Demand.blockCheck 56 = true := by decide +kernel
theorem chunk057 : Demand.blockCheck 57 = true := by decide +kernel
theorem chunk058 : Demand.blockCheck 58 = true := by decide +kernel
theorem chunk059 : Demand.blockCheck 59 = true := by decide +kernel
theorem chunk060 : Demand.blockCheck 60 = true := by decide +kernel
theorem chunk061 : Demand.blockCheck 61 = true := by decide +kernel
theorem chunk062 : Demand.blockCheck 62 = true := by decide +kernel
theorem chunk063 : Demand.blockCheck 63 = true := by decide +kernel

end SClean.DemandFacts03
