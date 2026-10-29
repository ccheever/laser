import STune.Split.Safety.OriginKinds

-- @ref LLP 0002.003#34-producers — kernel-check pointer-kind correspondence.
namespace STune.Split.Safety.OriginKinds
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked128 : chunk 128 = true := by decide +kernel
theorem checked129 : chunk 129 = true := by decide +kernel
theorem checked130 : chunk 130 = true := by decide +kernel
theorem checked131 : chunk 131 = true := by decide +kernel
theorem checked132 : chunk 132 = true := by decide +kernel
theorem checked133 : chunk 133 = true := by decide +kernel
theorem checked134 : chunk 134 = true := by decide +kernel
theorem checked135 : chunk 135 = true := by decide +kernel

end STune.Split.Safety.OriginKinds
