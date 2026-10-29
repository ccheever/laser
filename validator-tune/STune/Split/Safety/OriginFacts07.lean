import STune.Split.Safety.OriginKinds

-- @ref LLP 0002.003#34-producers — kernel-check pointer-kind correspondence.
namespace STune.Split.Safety.OriginKinds
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked056 : chunk 56 = true := by decide +kernel
theorem checked057 : chunk 57 = true := by decide +kernel
theorem checked058 : chunk 58 = true := by decide +kernel
theorem checked059 : chunk 59 = true := by decide +kernel
theorem checked060 : chunk 60 = true := by decide +kernel
theorem checked061 : chunk 61 = true := by decide +kernel
theorem checked062 : chunk 62 = true := by decide +kernel
theorem checked063 : chunk 63 = true := by decide +kernel

end STune.Split.Safety.OriginKinds
