import SShape.Split.Safety.Local

-- @ref LLP 0002.003#34-producers — kernel-check actual source liveness and instruction forms in bounded regions.
namespace SShape.Split.Safety.Local
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem checked50 : chunk 50 = true := by decide +kernel
theorem checked51 : chunk 51 = true := by decide +kernel
theorem checked52 : chunk 52 = true := by decide +kernel
theorem checked53 : chunk 53 = true := by decide +kernel
theorem checked54 : chunk 54 = true := by decide +kernel
theorem checked55 : chunk 55 = true := by decide +kernel
theorem checked56 : chunk 56 = true := by decide +kernel
theorem checked57 : chunk 57 = true := by decide +kernel
theorem checked58 : chunk 58 = true := by decide +kernel
theorem checked59 : chunk 59 = true := by decide +kernel
end SShape.Split.Safety.Local
