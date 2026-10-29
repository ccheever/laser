import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem o_040 : oldReturnChunk 40 = true := by decide +kernel
theorem o_041 : oldReturnChunk 41 = true := by decide +kernel
theorem o_042 : oldReturnChunk 42 = true := by decide +kernel
theorem o_043 : oldReturnChunk 43 = true := by decide +kernel
theorem o_044 : oldReturnChunk 44 = true := by decide +kernel
theorem o_045 : oldReturnChunk 45 = true := by decide +kernel
theorem o_046 : oldReturnChunk 46 = true := by decide +kernel
theorem o_047 : oldReturnChunk 47 = true := by decide +kernel
end SShape.Split.Values.Checks
