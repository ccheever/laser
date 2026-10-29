import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem o_064 : oldReturnChunk 64 = true := by decide +kernel
theorem o_065 : oldReturnChunk 65 = true := by decide +kernel
theorem o_066 : oldReturnChunk 66 = true := by decide +kernel
theorem o_067 : oldReturnChunk 67 = true := by decide +kernel
theorem o_068 : oldReturnChunk 68 = true := by decide +kernel
theorem o_069 : oldReturnChunk 69 = true := by decide +kernel
theorem o_070 : oldReturnChunk 70 = true := by decide +kernel
theorem o_071 : oldReturnChunk 71 = true := by decide +kernel
end SShape.Split.Values.Checks
