import STune.Split.Safety.OriginKinds

-- @ref LLP 0002.003#34-producers — kernel-check pointer-kind correspondence.
namespace STune.Split.Safety.OriginKinds
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked040 : chunk 40 = true := by decide +kernel
theorem checked041 : chunk 41 = true := by decide +kernel
theorem checked042 : chunk 42 = true := by decide +kernel
theorem checked043 : chunk 43 = true := by decide +kernel
theorem checked044 : chunk 44 = true := by decide +kernel
theorem checked045 : chunk 45 = true := by decide +kernel
theorem checked046 : chunk 46 = true := by decide +kernel
theorem checked047 : chunk 47 = true := by decide +kernel

end STune.Split.Safety.OriginKinds
