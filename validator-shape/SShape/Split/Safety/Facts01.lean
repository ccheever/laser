import SShape.Split.Safety.Local

-- @ref LLP 0002.003#34-producers — kernel-check actual source liveness and instruction forms in bounded regions.
namespace SShape.Split.Safety.Local
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem checked10 : chunk 10 = true := by decide +kernel
theorem checked11 : chunk 11 = true := by decide +kernel
theorem checked12 : chunk 12 = true := by decide +kernel
theorem checked13 : chunk 13 = true := by decide +kernel
theorem checked14 : chunk 14 = true := by decide +kernel
theorem checked15 : chunk 15 = true := by decide +kernel
theorem checked16 : chunk 16 = true := by decide +kernel
theorem checked17 : chunk 17 = true := by decide +kernel
theorem checked18 : chunk 18 = true := by decide +kernel
theorem checked19 : chunk 19 = true := by decide +kernel
end SShape.Split.Safety.Local
