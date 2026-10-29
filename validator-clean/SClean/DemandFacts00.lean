import SClean.Demand

namespace SClean.DemandFacts00
-- @ref LLP 0002.003#34-producers — kernel-check actual source effects and return-matched edges.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk000 : Demand.blockCheck 0 = true := by decide +kernel
theorem chunk001 : Demand.blockCheck 1 = true := by decide +kernel
theorem chunk002 : Demand.blockCheck 2 = true := by decide +kernel
theorem chunk003 : Demand.blockCheck 3 = true := by decide +kernel
theorem chunk004 : Demand.blockCheck 4 = true := by decide +kernel
theorem chunk005 : Demand.blockCheck 5 = true := by decide +kernel
theorem chunk006 : Demand.blockCheck 6 = true := by decide +kernel
theorem chunk007 : Demand.blockCheck 7 = true := by decide +kernel
theorem chunk008 : Demand.blockCheck 8 = true := by decide +kernel
theorem chunk009 : Demand.blockCheck 9 = true := by decide +kernel
theorem chunk010 : Demand.blockCheck 10 = true := by decide +kernel
theorem chunk011 : Demand.blockCheck 11 = true := by decide +kernel
theorem chunk012 : Demand.blockCheck 12 = true := by decide +kernel
theorem chunk013 : Demand.blockCheck 13 = true := by decide +kernel
theorem chunk014 : Demand.blockCheck 14 = true := by decide +kernel
theorem chunk015 : Demand.blockCheck 15 = true := by decide +kernel

end SClean.DemandFacts00
