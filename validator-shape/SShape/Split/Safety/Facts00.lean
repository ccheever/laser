import SShape.Split.Safety.Local

-- @ref LLP 0002.003#34-producers — kernel-check actual source liveness and instruction forms in bounded regions.
namespace SShape.Split.Safety.Local
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem checked00 : chunk 0 = true := by decide +kernel
theorem checked01 : chunk 1 = true := by decide +kernel
theorem checked02 : chunk 2 = true := by decide +kernel
theorem checked03 : chunk 3 = true := by decide +kernel
theorem checked04 : chunk 4 = true := by decide +kernel
theorem checked05 : chunk 5 = true := by decide +kernel
theorem checked06 : chunk 6 = true := by decide +kernel
theorem checked07 : chunk 7 = true := by decide +kernel
theorem checked08 : chunk 8 = true := by decide +kernel
theorem checked09 : chunk 9 = true := by decide +kernel
end SShape.Split.Safety.Local
