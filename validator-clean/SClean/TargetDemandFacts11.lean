import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0176 : TargetDemand.check 176 = true := by decide +kernel
theorem block_0177 : TargetDemand.check 177 = true := by decide +kernel
theorem block_0178 : TargetDemand.check 178 = true := by decide +kernel
theorem block_0179 : TargetDemand.check 179 = true := by decide +kernel
theorem block_0180 : TargetDemand.check 180 = true := by decide +kernel
theorem block_0181 : TargetDemand.check 181 = true := by decide +kernel
theorem block_0182 : TargetDemand.check 182 = true := by decide +kernel
theorem block_0183 : TargetDemand.check 183 = true := by decide +kernel
theorem block_0184 : TargetDemand.check 184 = true := by decide +kernel
theorem block_0185 : TargetDemand.check 185 = true := by decide +kernel
theorem block_0186 : TargetDemand.check 186 = true := by decide +kernel
theorem block_0187 : TargetDemand.check 187 = true := by decide +kernel
theorem block_0188 : TargetDemand.check 188 = true := by decide +kernel
theorem block_0189 : TargetDemand.check 189 = true := by decide +kernel
theorem block_0190 : TargetDemand.check 190 = true := by decide +kernel
theorem block_0191 : TargetDemand.check 191 = true := by decide +kernel

end SClean.TargetDemandFacts
