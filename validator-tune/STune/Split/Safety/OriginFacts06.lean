import STune.Split.Safety.OriginKinds

-- @ref LLP 0002.003#34-producers — kernel-check pointer-kind correspondence.
namespace STune.Split.Safety.OriginKinds
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked048 : chunk 48 = true := by decide +kernel
theorem checked049 : chunk 49 = true := by decide +kernel
theorem checked050 : chunk 50 = true := by decide +kernel
theorem checked051 : chunk 51 = true := by decide +kernel
theorem checked052 : chunk 52 = true := by decide +kernel
theorem checked053 : chunk 53 = true := by decide +kernel
theorem checked054 : chunk 54 = true := by decide +kernel
theorem checked055 : chunk 55 = true := by decide +kernel

end STune.Split.Safety.OriginKinds
