import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem g_056 : siteChunk 56 = true := by decide +kernel
theorem g_057 : siteChunk 57 = true := by decide +kernel
theorem g_058 : siteChunk 58 = true := by decide +kernel
theorem g_059 : siteChunk 59 = true := by decide +kernel
theorem g_060 : siteChunk 60 = true := by decide +kernel
theorem g_061 : siteChunk 61 = true := by decide +kernel
theorem g_062 : siteChunk 62 = true := by decide +kernel
theorem g_063 : siteChunk 63 = true := by decide +kernel
end SShape.Split.Values.Checks
