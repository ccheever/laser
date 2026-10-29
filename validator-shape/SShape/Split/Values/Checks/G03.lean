import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem g_024 : siteChunk 24 = true := by decide +kernel
theorem g_025 : siteChunk 25 = true := by decide +kernel
theorem g_026 : siteChunk 26 = true := by decide +kernel
theorem g_027 : siteChunk 27 = true := by decide +kernel
theorem g_028 : siteChunk 28 = true := by decide +kernel
theorem g_029 : siteChunk 29 = true := by decide +kernel
theorem g_030 : siteChunk 30 = true := by decide +kernel
theorem g_031 : siteChunk 31 = true := by decide +kernel
end SShape.Split.Values.Checks
