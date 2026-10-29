import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem g_040 : siteChunk 40 = true := by decide +kernel
theorem g_041 : siteChunk 41 = true := by decide +kernel
theorem g_042 : siteChunk 42 = true := by decide +kernel
theorem g_043 : siteChunk 43 = true := by decide +kernel
theorem g_044 : siteChunk 44 = true := by decide +kernel
theorem g_045 : siteChunk 45 = true := by decide +kernel
theorem g_046 : siteChunk 46 = true := by decide +kernel
theorem g_047 : siteChunk 47 = true := by decide +kernel
end SShape.Split.Values.Checks
