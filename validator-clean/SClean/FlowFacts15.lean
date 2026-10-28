import SClean.Flow

namespace SClean.FlowFacts15
-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block0240 : Flow.check (BlockData.blocks[240]'(by decide +kernel)) = true := by decide +kernel
theorem block0241 : Flow.check (BlockData.blocks[241]'(by decide +kernel)) = true := by decide +kernel
theorem block0242 : Flow.check (BlockData.blocks[242]'(by decide +kernel)) = true := by decide +kernel
theorem block0243 : Flow.check (BlockData.blocks[243]'(by decide +kernel)) = true := by decide +kernel
theorem block0244 : Flow.check (BlockData.blocks[244]'(by decide +kernel)) = true := by decide +kernel
theorem block0245 : Flow.check (BlockData.blocks[245]'(by decide +kernel)) = true := by decide +kernel
theorem block0246 : Flow.check (BlockData.blocks[246]'(by decide +kernel)) = true := by decide +kernel
theorem block0247 : Flow.check (BlockData.blocks[247]'(by decide +kernel)) = true := by decide +kernel
theorem block0248 : Flow.check (BlockData.blocks[248]'(by decide +kernel)) = true := by decide +kernel
theorem block0249 : Flow.check (BlockData.blocks[249]'(by decide +kernel)) = true := by decide +kernel
theorem block0250 : Flow.check (BlockData.blocks[250]'(by decide +kernel)) = true := by decide +kernel
theorem block0251 : Flow.check (BlockData.blocks[251]'(by decide +kernel)) = true := by decide +kernel
theorem block0252 : Flow.check (BlockData.blocks[252]'(by decide +kernel)) = true := by decide +kernel
theorem block0253 : Flow.check (BlockData.blocks[253]'(by decide +kernel)) = true := by decide +kernel
theorem block0254 : Flow.check (BlockData.blocks[254]'(by decide +kernel)) = true := by decide +kernel
theorem block0255 : Flow.check (BlockData.blocks[255]'(by decide +kernel)) = true := by decide +kernel

end SClean.FlowFacts15
