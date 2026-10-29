import SClean.Demand

namespace SClean.DemandFacts08
-- @ref LLP 0002.003#34-producers — kernel-check actual source effects and return-matched edges.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk128 : Demand.blockCheck 128 = true := by decide +kernel
theorem chunk129 : Demand.blockCheck 129 = true := by decide +kernel
theorem chunk130 : Demand.blockCheck 130 = true := by decide +kernel
theorem chunk131 : Demand.blockCheck 131 = true := by decide +kernel
theorem chunk132 : Demand.blockCheck 132 = true := by decide +kernel
theorem chunk133 : Demand.blockCheck 133 = true := by decide +kernel
theorem chunk134 : Demand.blockCheck 134 = true := by decide +kernel

end SClean.DemandFacts08
