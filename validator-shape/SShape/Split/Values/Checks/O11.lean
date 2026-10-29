import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem o_088 : oldReturnChunk 88 = true := by decide +kernel
theorem o_089 : oldReturnChunk 89 = true := by decide +kernel
theorem o_090 : oldReturnChunk 90 = true := by decide +kernel
theorem o_091 : oldReturnChunk 91 = true := by decide +kernel
theorem o_092 : oldReturnChunk 92 = true := by decide +kernel
theorem o_093 : oldReturnChunk 93 = true := by decide +kernel
theorem o_094 : oldReturnChunk 94 = true := by decide +kernel
end SShape.Split.Values.Checks
