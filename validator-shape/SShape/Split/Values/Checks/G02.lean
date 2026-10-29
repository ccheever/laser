import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem g_016 : siteChunk 16 = true := by decide +kernel
theorem g_017 : siteChunk 17 = true := by decide +kernel
theorem g_018 : siteChunk 18 = true := by decide +kernel
theorem g_019 : siteChunk 19 = true := by decide +kernel
theorem g_020 : siteChunk 20 = true := by decide +kernel
theorem g_021 : siteChunk 21 = true := by decide +kernel
theorem g_022 : siteChunk 22 = true := by decide +kernel
theorem g_023 : siteChunk 23 = true := by decide +kernel
end SShape.Split.Values.Checks
