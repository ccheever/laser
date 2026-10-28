import SClean.Demand

namespace SClean.DemandFacts02
-- @ref LLP 0002.003#34-producers — kernel-check actual source effects and return-matched edges.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk032 : Demand.blockCheck 32 = true := by decide +kernel
theorem chunk033 : Demand.blockCheck 33 = true := by decide +kernel
theorem chunk034 : Demand.blockCheck 34 = true := by decide +kernel
theorem chunk035 : Demand.blockCheck 35 = true := by decide +kernel
theorem chunk036 : Demand.blockCheck 36 = true := by decide +kernel
theorem chunk037 : Demand.blockCheck 37 = true := by decide +kernel
theorem chunk038 : Demand.blockCheck 38 = true := by decide +kernel
theorem chunk039 : Demand.blockCheck 39 = true := by decide +kernel
theorem chunk040 : Demand.blockCheck 40 = true := by decide +kernel
theorem chunk041 : Demand.blockCheck 41 = true := by decide +kernel
theorem chunk042 : Demand.blockCheck 42 = true := by decide +kernel
theorem chunk043 : Demand.blockCheck 43 = true := by decide +kernel
theorem chunk044 : Demand.blockCheck 44 = true := by decide +kernel
theorem chunk045 : Demand.blockCheck 45 = true := by decide +kernel
theorem chunk046 : Demand.blockCheck 46 = true := by decide +kernel
theorem chunk047 : Demand.blockCheck 47 = true := by decide +kernel

end SClean.DemandFacts02
