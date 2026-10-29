import SClean.Demand

namespace SClean.DemandFacts05
-- @ref LLP 0002.003#34-producers — kernel-check actual source effects and return-matched edges.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk080 : Demand.blockCheck 80 = true := by decide +kernel
theorem chunk081 : Demand.blockCheck 81 = true := by decide +kernel
theorem chunk082 : Demand.blockCheck 82 = true := by decide +kernel
theorem chunk083 : Demand.blockCheck 83 = true := by decide +kernel
theorem chunk084 : Demand.blockCheck 84 = true := by decide +kernel
theorem chunk085 : Demand.blockCheck 85 = true := by decide +kernel
theorem chunk086 : Demand.blockCheck 86 = true := by decide +kernel
theorem chunk087 : Demand.blockCheck 87 = true := by decide +kernel
theorem chunk088 : Demand.blockCheck 88 = true := by decide +kernel
theorem chunk089 : Demand.blockCheck 89 = true := by decide +kernel
theorem chunk090 : Demand.blockCheck 90 = true := by decide +kernel
theorem chunk091 : Demand.blockCheck 91 = true := by decide +kernel
theorem chunk092 : Demand.blockCheck 92 = true := by decide +kernel
theorem chunk093 : Demand.blockCheck 93 = true := by decide +kernel
theorem chunk094 : Demand.blockCheck 94 = true := by decide +kernel
theorem chunk095 : Demand.blockCheck 95 = true := by decide +kernel

end SClean.DemandFacts05
