import STune.Split.Safety.OriginKinds

-- @ref LLP 0002.003#34-producers — kernel-check pointer-kind correspondence.
namespace STune.Split.Safety.OriginKinds
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked016 : chunk 16 = true := by decide +kernel
theorem checked017 : chunk 17 = true := by decide +kernel
theorem checked018 : chunk 18 = true := by decide +kernel
theorem checked019 : chunk 19 = true := by decide +kernel
theorem checked020 : chunk 20 = true := by decide +kernel
theorem checked021 : chunk 21 = true := by decide +kernel
theorem checked022 : chunk 22 = true := by decide +kernel
theorem checked023 : chunk 23 = true := by decide +kernel

end STune.Split.Safety.OriginKinds
