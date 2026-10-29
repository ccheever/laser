import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem g_000 : siteChunk 0 = true := by decide +kernel
theorem g_001 : siteChunk 1 = true := by decide +kernel
theorem g_002 : siteChunk 2 = true := by decide +kernel
theorem g_003 : siteChunk 3 = true := by decide +kernel
theorem g_004 : siteChunk 4 = true := by decide +kernel
theorem g_005 : siteChunk 5 = true := by decide +kernel
theorem g_006 : siteChunk 6 = true := by decide +kernel
theorem g_007 : siteChunk 7 = true := by decide +kernel
end SShape.Split.Values.Checks
