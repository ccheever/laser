import SShape.Split.Safety.Local

-- @ref LLP 0002.003#34-producers — kernel-check actual source liveness and instruction forms in bounded regions.
namespace SShape.Split.Safety.Local
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem checked30 : chunk 30 = true := by decide +kernel
theorem checked31 : chunk 31 = true := by decide +kernel
theorem checked32 : chunk 32 = true := by decide +kernel
theorem checked33 : chunk 33 = true := by decide +kernel
theorem checked34 : chunk 34 = true := by decide +kernel
theorem checked35 : chunk 35 = true := by decide +kernel
theorem checked36 : chunk 36 = true := by decide +kernel
theorem checked37 : chunk 37 = true := by decide +kernel
theorem checked38 : chunk 38 = true := by decide +kernel
theorem checked39 : chunk 39 = true := by decide +kernel
end SShape.Split.Safety.Local
