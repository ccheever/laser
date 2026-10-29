import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem g_032 : siteChunk 32 = true := by decide +kernel
theorem g_033 : siteChunk 33 = true := by decide +kernel
theorem g_034 : siteChunk 34 = true := by decide +kernel
theorem g_035 : siteChunk 35 = true := by decide +kernel
theorem g_036 : siteChunk 36 = true := by decide +kernel
theorem g_037 : siteChunk 37 = true := by decide +kernel
theorem g_038 : siteChunk 38 = true := by decide +kernel
theorem g_039 : siteChunk 39 = true := by decide +kernel
end SShape.Split.Values.Checks
