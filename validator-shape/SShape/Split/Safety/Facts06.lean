import SShape.Split.Safety.Local

-- @ref LLP 0002.003#34-producers — kernel-check actual source liveness and instruction forms in bounded regions.
namespace SShape.Split.Safety.Local
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem checked60 : chunk 60 = true := by decide +kernel
theorem checked61 : chunk 61 = true := by decide +kernel
theorem checked62 : chunk 62 = true := by decide +kernel
theorem checked63 : chunk 63 = true := by decide +kernel
theorem checked64 : chunk 64 = true := by decide +kernel
theorem checked65 : chunk 65 = true := by decide +kernel
theorem checked66 : chunk 66 = true := by decide +kernel
theorem checked67 : chunk 67 = true := by decide +kernel
theorem checked68 : chunk 68 = true := by decide +kernel
theorem checked69 : chunk 69 = true := by decide +kernel
end SShape.Split.Safety.Local
