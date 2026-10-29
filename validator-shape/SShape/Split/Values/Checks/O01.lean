import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem o_008 : oldReturnChunk 8 = true := by decide +kernel
theorem o_009 : oldReturnChunk 9 = true := by decide +kernel
theorem o_010 : oldReturnChunk 10 = true := by decide +kernel
theorem o_011 : oldReturnChunk 11 = true := by decide +kernel
theorem o_012 : oldReturnChunk 12 = true := by decide +kernel
theorem o_013 : oldReturnChunk 13 = true := by decide +kernel
theorem o_014 : oldReturnChunk 14 = true := by decide +kernel
theorem o_015 : oldReturnChunk 15 = true := by decide +kernel
end SShape.Split.Values.Checks
