import SShape.Split.Safety.Local

-- @ref LLP 0002.003#34-producers — kernel-check actual source liveness and instruction forms in bounded regions.
namespace SShape.Split.Safety.Local
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem checked40 : chunk 40 = true := by decide +kernel
theorem checked41 : chunk 41 = true := by decide +kernel
theorem checked42 : chunk 42 = true := by decide +kernel
theorem checked43 : chunk 43 = true := by decide +kernel
theorem checked44 : chunk 44 = true := by decide +kernel
theorem checked45 : chunk 45 = true := by decide +kernel
theorem checked46 : chunk 46 = true := by decide +kernel
theorem checked47 : chunk 47 = true := by decide +kernel
theorem checked48 : chunk 48 = true := by decide +kernel
theorem checked49 : chunk 49 = true := by decide +kernel
end SShape.Split.Safety.Local
