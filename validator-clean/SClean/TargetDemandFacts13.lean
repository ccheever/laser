import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0208 : TargetDemand.check 208 = true := by decide +kernel
theorem block_0209 : TargetDemand.check 209 = true := by decide +kernel
theorem block_0210 : TargetDemand.check 210 = true := by decide +kernel
theorem block_0211 : TargetDemand.check 211 = true := by decide +kernel
theorem block_0212 : TargetDemand.check 212 = true := by decide +kernel
theorem block_0213 : TargetDemand.check 213 = true := by decide +kernel
theorem block_0214 : TargetDemand.check 214 = true := by decide +kernel
theorem block_0215 : TargetDemand.check 215 = true := by decide +kernel
theorem block_0216 : TargetDemand.check 216 = true := by decide +kernel
theorem block_0217 : TargetDemand.check 217 = true := by decide +kernel
theorem block_0218 : TargetDemand.check 218 = true := by decide +kernel
theorem block_0219 : TargetDemand.check 219 = true := by decide +kernel
theorem block_0220 : TargetDemand.check 220 = true := by decide +kernel
theorem block_0221 : TargetDemand.check 221 = true := by decide +kernel
theorem block_0222 : TargetDemand.check 222 = true := by decide +kernel
theorem block_0223 : TargetDemand.check 223 = true := by decide +kernel

end SClean.TargetDemandFacts
