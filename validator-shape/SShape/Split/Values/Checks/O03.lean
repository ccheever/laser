import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem o_024 : oldReturnChunk 24 = true := by decide +kernel
theorem o_025 : oldReturnChunk 25 = true := by decide +kernel
theorem o_026 : oldReturnChunk 26 = true := by decide +kernel
theorem o_027 : oldReturnChunk 27 = true := by decide +kernel
theorem o_028 : oldReturnChunk 28 = true := by decide +kernel
theorem o_029 : oldReturnChunk 29 = true := by decide +kernel
theorem o_030 : oldReturnChunk 30 = true := by decide +kernel
theorem o_031 : oldReturnChunk 31 = true := by decide +kernel
end SShape.Split.Values.Checks
