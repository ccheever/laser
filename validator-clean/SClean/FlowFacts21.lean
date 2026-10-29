import SClean.Flow

namespace SClean.FlowFacts21
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0336 : Flow.check (BlockData.blocks[336]'(by decide +kernel)) = true := by decide +kernel
theorem block0337 : Flow.check (BlockData.blocks[337]'(by decide +kernel)) = true := by decide +kernel
theorem block0338 : Flow.check (BlockData.blocks[338]'(by decide +kernel)) = true := by decide +kernel
theorem block0339 : Flow.check (BlockData.blocks[339]'(by decide +kernel)) = true := by decide +kernel
theorem block0340 : Flow.check (BlockData.blocks[340]'(by decide +kernel)) = true := by decide +kernel
theorem block0341 : Flow.check (BlockData.blocks[341]'(by decide +kernel)) = true := by decide +kernel
theorem block0342 : Flow.check (BlockData.blocks[342]'(by decide +kernel)) = true := by decide +kernel
theorem block0343 : Flow.check (BlockData.blocks[343]'(by decide +kernel)) = true := by decide +kernel
theorem block0344 : Flow.check (BlockData.blocks[344]'(by decide +kernel)) = true := by decide +kernel
theorem block0345 : Flow.check (BlockData.blocks[345]'(by decide +kernel)) = true := by decide +kernel
theorem block0346 : Flow.check (BlockData.blocks[346]'(by decide +kernel)) = true := by decide +kernel
theorem block0347 : Flow.check (BlockData.blocks[347]'(by decide +kernel)) = true := by decide +kernel
theorem block0348 : Flow.check (BlockData.blocks[348]'(by decide +kernel)) = true := by decide +kernel
theorem block0349 : Flow.check (BlockData.blocks[349]'(by decide +kernel)) = true := by decide +kernel
theorem block0350 : Flow.check (BlockData.blocks[350]'(by decide +kernel)) = true := by decide +kernel
theorem block0351 : Flow.check (BlockData.blocks[351]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts21
