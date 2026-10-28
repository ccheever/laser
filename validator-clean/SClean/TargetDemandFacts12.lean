import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0192 : TargetDemand.check 192 = true := by decide +kernel
theorem block_0193 : TargetDemand.check 193 = true := by decide +kernel
theorem block_0194 : TargetDemand.check 194 = true := by decide +kernel
theorem block_0195 : TargetDemand.check 195 = true := by decide +kernel
theorem block_0196 : TargetDemand.check 196 = true := by decide +kernel
theorem block_0197 : TargetDemand.check 197 = true := by decide +kernel
theorem block_0198 : TargetDemand.check 198 = true := by decide +kernel
theorem block_0199 : TargetDemand.check 199 = true := by decide +kernel
theorem block_0200 : TargetDemand.check 200 = true := by decide +kernel
theorem block_0201 : TargetDemand.check 201 = true := by decide +kernel
theorem block_0202 : TargetDemand.check 202 = true := by decide +kernel
theorem block_0203 : TargetDemand.check 203 = true := by decide +kernel
theorem block_0204 : TargetDemand.check 204 = true := by decide +kernel
theorem block_0205 : TargetDemand.check 205 = true := by decide +kernel
theorem block_0206 : TargetDemand.check 206 = true := by decide +kernel
theorem block_0207 : TargetDemand.check 207 = true := by decide +kernel

end SClean.TargetDemandFacts
