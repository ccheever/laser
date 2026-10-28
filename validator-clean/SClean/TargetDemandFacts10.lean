import SClean.TargetDemand

/-! [inferred] Bounded kernel reductions of target demand.
-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.
-/
namespace SClean.TargetDemandFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_0160 : TargetDemand.check 160 = true := by decide +kernel
theorem block_0161 : TargetDemand.check 161 = true := by decide +kernel
theorem block_0162 : TargetDemand.check 162 = true := by decide +kernel
theorem block_0163 : TargetDemand.check 163 = true := by decide +kernel
theorem block_0164 : TargetDemand.check 164 = true := by decide +kernel
theorem block_0165 : TargetDemand.check 165 = true := by decide +kernel
theorem block_0166 : TargetDemand.check 166 = true := by decide +kernel
theorem block_0167 : TargetDemand.check 167 = true := by decide +kernel
theorem block_0168 : TargetDemand.check 168 = true := by decide +kernel
theorem block_0169 : TargetDemand.check 169 = true := by decide +kernel
theorem block_0170 : TargetDemand.check 170 = true := by decide +kernel
theorem block_0171 : TargetDemand.check 171 = true := by decide +kernel
theorem block_0172 : TargetDemand.check 172 = true := by decide +kernel
theorem block_0173 : TargetDemand.check 173 = true := by decide +kernel
theorem block_0174 : TargetDemand.check 174 = true := by decide +kernel
theorem block_0175 : TargetDemand.check 175 = true := by decide +kernel

end SClean.TargetDemandFacts
