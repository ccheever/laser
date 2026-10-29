import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem o_072 : oldReturnChunk 72 = true := by decide +kernel
theorem o_073 : oldReturnChunk 73 = true := by decide +kernel
theorem o_074 : oldReturnChunk 74 = true := by decide +kernel
theorem o_075 : oldReturnChunk 75 = true := by decide +kernel
theorem o_076 : oldReturnChunk 76 = true := by decide +kernel
theorem o_077 : oldReturnChunk 77 = true := by decide +kernel
theorem o_078 : oldReturnChunk 78 = true := by decide +kernel
theorem o_079 : oldReturnChunk 79 = true := by decide +kernel
end SShape.Split.Values.Checks
