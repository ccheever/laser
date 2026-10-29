import SShape.Split.Values.Demand

-- @ref LLP 0002.003#34-producers — small kernel-checked certificate chunks.
namespace SShape.Split.Values.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem g_064 : siteChunk 64 = true := by decide +kernel
theorem g_065 : siteChunk 65 = true := by decide +kernel
theorem g_066 : siteChunk 66 = true := by decide +kernel
theorem g_067 : siteChunk 67 = true := by decide +kernel
theorem g_068 : siteChunk 68 = true := by decide +kernel
theorem g_069 : siteChunk 69 = true := by decide +kernel
end SShape.Split.Values.Checks
