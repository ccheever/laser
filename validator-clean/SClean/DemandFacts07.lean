import SClean.Demand

namespace SClean.DemandFacts07
-- @ref LLP 0002.003#34-producers — kernel-check actual source effects and return-matched edges.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk112 : Demand.blockCheck 112 = true := by decide +kernel
theorem chunk113 : Demand.blockCheck 113 = true := by decide +kernel
theorem chunk114 : Demand.blockCheck 114 = true := by decide +kernel
theorem chunk115 : Demand.blockCheck 115 = true := by decide +kernel
theorem chunk116 : Demand.blockCheck 116 = true := by decide +kernel
theorem chunk117 : Demand.blockCheck 117 = true := by decide +kernel
theorem chunk118 : Demand.blockCheck 118 = true := by decide +kernel
theorem chunk119 : Demand.blockCheck 119 = true := by decide +kernel
theorem chunk120 : Demand.blockCheck 120 = true := by decide +kernel
theorem chunk121 : Demand.blockCheck 121 = true := by decide +kernel
theorem chunk122 : Demand.blockCheck 122 = true := by decide +kernel
theorem chunk123 : Demand.blockCheck 123 = true := by decide +kernel
theorem chunk124 : Demand.blockCheck 124 = true := by decide +kernel
theorem chunk125 : Demand.blockCheck 125 = true := by decide +kernel
theorem chunk126 : Demand.blockCheck 126 = true := by decide +kernel
theorem chunk127 : Demand.blockCheck 127 = true := by decide +kernel

end SClean.DemandFacts07
