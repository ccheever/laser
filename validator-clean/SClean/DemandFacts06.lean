import SClean.Demand

namespace SClean.DemandFacts06
-- @ref LLP 0002.003#34-producers — kernel-check actual source effects and return-matched edges.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk096 : Demand.blockCheck 96 = true := by decide +kernel
theorem chunk097 : Demand.blockCheck 97 = true := by decide +kernel
theorem chunk098 : Demand.blockCheck 98 = true := by decide +kernel
theorem chunk099 : Demand.blockCheck 99 = true := by decide +kernel
theorem chunk100 : Demand.blockCheck 100 = true := by decide +kernel
theorem chunk101 : Demand.blockCheck 101 = true := by decide +kernel
theorem chunk102 : Demand.blockCheck 102 = true := by decide +kernel
theorem chunk103 : Demand.blockCheck 103 = true := by decide +kernel
theorem chunk104 : Demand.blockCheck 104 = true := by decide +kernel
theorem chunk105 : Demand.blockCheck 105 = true := by decide +kernel
theorem chunk106 : Demand.blockCheck 106 = true := by decide +kernel
theorem chunk107 : Demand.blockCheck 107 = true := by decide +kernel
theorem chunk108 : Demand.blockCheck 108 = true := by decide +kernel
theorem chunk109 : Demand.blockCheck 109 = true := by decide +kernel
theorem chunk110 : Demand.blockCheck 110 = true := by decide +kernel
theorem chunk111 : Demand.blockCheck 111 = true := by decide +kernel

end SClean.DemandFacts06
