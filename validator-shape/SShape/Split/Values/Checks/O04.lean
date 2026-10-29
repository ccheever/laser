import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem o_032 : oldReturnChunk 32 = true := by decide +kernel
theorem o_033 : oldReturnChunk 33 = true := by decide +kernel
theorem o_034 : oldReturnChunk 34 = true := by decide +kernel
theorem o_035 : oldReturnChunk 35 = true := by decide +kernel
theorem o_036 : oldReturnChunk 36 = true := by decide +kernel
theorem o_037 : oldReturnChunk 37 = true := by decide +kernel
theorem o_038 : oldReturnChunk 38 = true := by decide +kernel
theorem o_039 : oldReturnChunk 39 = true := by decide +kernel
end SShape.Split.Values.Checks
