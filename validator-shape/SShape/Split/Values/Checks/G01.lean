import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem g_008 : siteChunk 8 = true := by decide +kernel
theorem g_009 : siteChunk 9 = true := by decide +kernel
theorem g_010 : siteChunk 10 = true := by decide +kernel
theorem g_011 : siteChunk 11 = true := by decide +kernel
theorem g_012 : siteChunk 12 = true := by decide +kernel
theorem g_013 : siteChunk 13 = true := by decide +kernel
theorem g_014 : siteChunk 14 = true := by decide +kernel
theorem g_015 : siteChunk 15 = true := by decide +kernel
end SShape.Split.Values.Checks
