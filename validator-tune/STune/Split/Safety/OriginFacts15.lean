import STune.Split.Safety.OriginKinds

-- @ref LLP 0002.003#34-producers — kernel-check pointer-kind correspondence.
namespace STune.Split.Safety.OriginKinds
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked120 : chunk 120 = true := by decide +kernel
theorem checked121 : chunk 121 = true := by decide +kernel
theorem checked122 : chunk 122 = true := by decide +kernel
theorem checked123 : chunk 123 = true := by decide +kernel
theorem checked124 : chunk 124 = true := by decide +kernel
theorem checked125 : chunk 125 = true := by decide +kernel
theorem checked126 : chunk 126 = true := by decide +kernel
theorem checked127 : chunk 127 = true := by decide +kernel

end STune.Split.Safety.OriginKinds
