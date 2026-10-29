import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem o_048 : oldReturnChunk 48 = true := by decide +kernel
theorem o_049 : oldReturnChunk 49 = true := by decide +kernel
theorem o_050 : oldReturnChunk 50 = true := by decide +kernel
theorem o_051 : oldReturnChunk 51 = true := by decide +kernel
theorem o_052 : oldReturnChunk 52 = true := by decide +kernel
theorem o_053 : oldReturnChunk 53 = true := by decide +kernel
theorem o_054 : oldReturnChunk 54 = true := by decide +kernel
theorem o_055 : oldReturnChunk 55 = true := by decide +kernel
end SShape.Split.Values.Checks
