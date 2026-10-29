import STune.Split.Safety.OriginKinds

-- @ref LLP 0002.003#34-producers — kernel-check pointer-kind correspondence.
namespace STune.Split.Safety.OriginKinds
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked080 : chunk 80 = true := by decide +kernel
theorem checked081 : chunk 81 = true := by decide +kernel
theorem checked082 : chunk 82 = true := by decide +kernel
theorem checked083 : chunk 83 = true := by decide +kernel
theorem checked084 : chunk 84 = true := by decide +kernel
theorem checked085 : chunk 85 = true := by decide +kernel
theorem checked086 : chunk 86 = true := by decide +kernel
theorem checked087 : chunk 87 = true := by decide +kernel

end STune.Split.Safety.OriginKinds
