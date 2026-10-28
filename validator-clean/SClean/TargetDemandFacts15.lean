import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0240 : TargetDemand.check 240 = true := by decide +kernel
theorem block_0241 : TargetDemand.check 241 = true := by decide +kernel
theorem block_0242 : TargetDemand.check 242 = true := by decide +kernel
theorem block_0243 : TargetDemand.check 243 = true := by decide +kernel
theorem block_0244 : TargetDemand.check 244 = true := by decide +kernel
theorem block_0245 : TargetDemand.check 245 = true := by decide +kernel
theorem block_0246 : TargetDemand.check 246 = true := by decide +kernel
theorem block_0247 : TargetDemand.check 247 = true := by decide +kernel
theorem block_0248 : TargetDemand.check 248 = true := by decide +kernel
theorem block_0249 : TargetDemand.check 249 = true := by decide +kernel
theorem block_0250 : TargetDemand.check 250 = true := by decide +kernel
theorem block_0251 : TargetDemand.check 251 = true := by decide +kernel
theorem block_0252 : TargetDemand.check 252 = true := by decide +kernel
theorem block_0253 : TargetDemand.check 253 = true := by decide +kernel
theorem block_0254 : TargetDemand.check 254 = true := by decide +kernel
theorem block_0255 : TargetDemand.check 255 = true := by decide +kernel

end SClean.TargetDemandFacts
