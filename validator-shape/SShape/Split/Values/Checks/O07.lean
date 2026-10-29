import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem o_056 : oldReturnChunk 56 = true := by decide +kernel
theorem o_057 : oldReturnChunk 57 = true := by decide +kernel
theorem o_058 : oldReturnChunk 58 = true := by decide +kernel
theorem o_059 : oldReturnChunk 59 = true := by decide +kernel
theorem o_060 : oldReturnChunk 60 = true := by decide +kernel
theorem o_061 : oldReturnChunk 61 = true := by decide +kernel
theorem o_062 : oldReturnChunk 62 = true := by decide +kernel
theorem o_063 : oldReturnChunk 63 = true := by decide +kernel
end SShape.Split.Values.Checks
