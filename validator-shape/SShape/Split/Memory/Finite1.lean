import SShape.Split.Memory.Demand

-- @ref LLP 0002.003#34-producers — bounded kernel checks of actual boundary demand.
namespace SShape.Split.Memory.Demand
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_014 : chunk 14 = true := by decide +kernel
theorem chunk_015 : chunk 15 = true := by decide +kernel
theorem chunk_016 : chunk 16 = true := by decide +kernel
theorem chunk_017 : chunk 17 = true := by decide +kernel
theorem chunk_018 : chunk 18 = true := by decide +kernel
theorem chunk_019 : chunk 19 = true := by decide +kernel
theorem chunk_020 : chunk 20 = true := by decide +kernel
theorem chunk_021 : chunk 21 = true := by decide +kernel
theorem chunk_022 : chunk 22 = true := by decide +kernel
theorem chunk_023 : chunk 23 = true := by decide +kernel
theorem chunk_024 : chunk 24 = true := by decide +kernel
theorem chunk_025 : chunk 25 = true := by decide +kernel
theorem chunk_026 : chunk 26 = true := by decide +kernel
theorem chunk_027 : chunk 27 = true := by decide +kernel

end SShape.Split.Memory.Demand
