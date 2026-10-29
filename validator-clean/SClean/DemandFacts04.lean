import SClean.Demand

namespace SClean.DemandFacts04
-- @ref LLP 0002.003#34-producers — kernel-check actual source effects and return-matched edges.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk064 : Demand.blockCheck 64 = true := by decide +kernel
theorem chunk065 : Demand.blockCheck 65 = true := by decide +kernel
theorem chunk066 : Demand.blockCheck 66 = true := by decide +kernel
theorem chunk067 : Demand.blockCheck 67 = true := by decide +kernel
theorem chunk068 : Demand.blockCheck 68 = true := by decide +kernel
theorem chunk069 : Demand.blockCheck 69 = true := by decide +kernel
theorem chunk070 : Demand.blockCheck 70 = true := by decide +kernel
theorem chunk071 : Demand.blockCheck 71 = true := by decide +kernel
theorem chunk072 : Demand.blockCheck 72 = true := by decide +kernel
theorem chunk073 : Demand.blockCheck 73 = true := by decide +kernel
theorem chunk074 : Demand.blockCheck 74 = true := by decide +kernel
theorem chunk075 : Demand.blockCheck 75 = true := by decide +kernel
theorem chunk076 : Demand.blockCheck 76 = true := by decide +kernel
theorem chunk077 : Demand.blockCheck 77 = true := by decide +kernel
theorem chunk078 : Demand.blockCheck 78 = true := by decide +kernel
theorem chunk079 : Demand.blockCheck 79 = true := by decide +kernel

end SClean.DemandFacts04
