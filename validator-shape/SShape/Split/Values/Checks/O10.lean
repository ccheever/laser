import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem o_080 : oldReturnChunk 80 = true := by decide +kernel
theorem o_081 : oldReturnChunk 81 = true := by decide +kernel
theorem o_082 : oldReturnChunk 82 = true := by decide +kernel
theorem o_083 : oldReturnChunk 83 = true := by decide +kernel
theorem o_084 : oldReturnChunk 84 = true := by decide +kernel
theorem o_085 : oldReturnChunk 85 = true := by decide +kernel
theorem o_086 : oldReturnChunk 86 = true := by decide +kernel
theorem o_087 : oldReturnChunk 87 = true := by decide +kernel
end SShape.Split.Values.Checks
