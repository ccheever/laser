import SShape.Split.Safety.Local

-- @ref LLP 0002.003#34-producers — kernel-check actual source liveness and instruction forms in bounded regions.
namespace SShape.Split.Safety.Local
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem checked20 : chunk 20 = true := by decide +kernel
theorem checked21 : chunk 21 = true := by decide +kernel
theorem checked22 : chunk 22 = true := by decide +kernel
theorem checked23 : chunk 23 = true := by decide +kernel
theorem checked24 : chunk 24 = true := by decide +kernel
theorem checked25 : chunk 25 = true := by decide +kernel
theorem checked26 : chunk 26 = true := by decide +kernel
theorem checked27 : chunk 27 = true := by decide +kernel
theorem checked28 : chunk 28 = true := by decide +kernel
theorem checked29 : chunk 29 = true := by decide +kernel
end SShape.Split.Safety.Local
