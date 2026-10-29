import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem g_048 : siteChunk 48 = true := by decide +kernel
theorem g_049 : siteChunk 49 = true := by decide +kernel
theorem g_050 : siteChunk 50 = true := by decide +kernel
theorem g_051 : siteChunk 51 = true := by decide +kernel
theorem g_052 : siteChunk 52 = true := by decide +kernel
theorem g_053 : siteChunk 53 = true := by decide +kernel
theorem g_054 : siteChunk 54 = true := by decide +kernel
theorem g_055 : siteChunk 55 = true := by decide +kernel
end SShape.Split.Values.Checks
