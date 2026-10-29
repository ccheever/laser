import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem o_000 : oldReturnChunk 0 = true := by decide +kernel
theorem o_001 : oldReturnChunk 1 = true := by decide +kernel
theorem o_002 : oldReturnChunk 2 = true := by decide +kernel
theorem o_003 : oldReturnChunk 3 = true := by decide +kernel
theorem o_004 : oldReturnChunk 4 = true := by decide +kernel
theorem o_005 : oldReturnChunk 5 = true := by decide +kernel
theorem o_006 : oldReturnChunk 6 = true := by decide +kernel
theorem o_007 : oldReturnChunk 7 = true := by decide +kernel
end SShape.Split.Values.Checks
