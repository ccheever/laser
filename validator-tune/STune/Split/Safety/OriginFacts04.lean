import STune.Split.Safety.OriginKinds

-- @ref LLP 0002.003#34-producers — kernel-check pointer-kind correspondence.
namespace STune.Split.Safety.OriginKinds
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked032 : chunk 32 = true := by decide +kernel
theorem checked033 : chunk 33 = true := by decide +kernel
theorem checked034 : chunk 34 = true := by decide +kernel
theorem checked035 : chunk 35 = true := by decide +kernel
theorem checked036 : chunk 36 = true := by decide +kernel
theorem checked037 : chunk 37 = true := by decide +kernel
theorem checked038 : chunk 38 = true := by decide +kernel
theorem checked039 : chunk 39 = true := by decide +kernel

end STune.Split.Safety.OriginKinds
