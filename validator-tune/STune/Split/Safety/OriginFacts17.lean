import STune.Split.Safety.OriginKinds

-- @ref LLP 0002.003#34-producers — kernel-check pointer-kind correspondence.
namespace STune.Split.Safety.OriginKinds
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked136 : chunk 136 = true := by decide +kernel
theorem checked137 : chunk 137 = true := by decide +kernel
theorem checked138 : chunk 138 = true := by decide +kernel
theorem checked139 : chunk 139 = true := by decide +kernel
theorem checked140 : chunk 140 = true := by decide +kernel

end STune.Split.Safety.OriginKinds
