import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem o_016 : oldReturnChunk 16 = true := by decide +kernel
theorem o_017 : oldReturnChunk 17 = true := by decide +kernel
theorem o_018 : oldReturnChunk 18 = true := by decide +kernel
theorem o_019 : oldReturnChunk 19 = true := by decide +kernel
theorem o_020 : oldReturnChunk 20 = true := by decide +kernel
theorem o_021 : oldReturnChunk 21 = true := by decide +kernel
theorem o_022 : oldReturnChunk 22 = true := by decide +kernel
theorem o_023 : oldReturnChunk 23 = true := by decide +kernel
end SShape.Split.Values.Checks
