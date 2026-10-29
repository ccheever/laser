import SShape.Split.Memory.Demand

-- @ref LLP 0002.003#34-producers — bounded kernel checks of actual boundary demand.
namespace SShape.Split.Memory.Demand
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_042 : chunk 42 = true := by decide +kernel
theorem chunk_043 : chunk 43 = true := by decide +kernel
theorem chunk_044 : chunk 44 = true := by decide +kernel
theorem chunk_045 : chunk 45 = true := by decide +kernel
theorem chunk_046 : chunk 46 = true := by decide +kernel
theorem chunk_047 : chunk 47 = true := by decide +kernel
theorem chunk_048 : chunk 48 = true := by decide +kernel
theorem chunk_049 : chunk 49 = true := by decide +kernel
theorem chunk_050 : chunk 50 = true := by decide +kernel
theorem chunk_051 : chunk 51 = true := by decide +kernel
theorem chunk_052 : chunk 52 = true := by decide +kernel
theorem chunk_053 : chunk 53 = true := by decide +kernel
theorem chunk_054 : chunk 54 = true := by decide +kernel
theorem chunk_055 : chunk 55 = true := by decide +kernel

end SShape.Split.Memory.Demand
