import STune.Split.Safety.OriginKinds

-- @ref LLP 0002.003#34-producers — kernel-check pointer-kind correspondence.
namespace STune.Split.Safety.OriginKinds
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked088 : chunk 88 = true := by decide +kernel
theorem checked089 : chunk 89 = true := by decide +kernel
theorem checked090 : chunk 90 = true := by decide +kernel
theorem checked091 : chunk 91 = true := by decide +kernel
theorem checked092 : chunk 92 = true := by decide +kernel
theorem checked093 : chunk 93 = true := by decide +kernel
theorem checked094 : chunk 94 = true := by decide +kernel
theorem checked095 : chunk 95 = true := by decide +kernel

end STune.Split.Safety.OriginKinds
