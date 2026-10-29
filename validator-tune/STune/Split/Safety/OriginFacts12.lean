import STune.Split.Safety.OriginKinds

-- @ref LLP 0002.003#34-producers — kernel-check pointer-kind correspondence.
namespace STune.Split.Safety.OriginKinds
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked096 : chunk 96 = true := by decide +kernel
theorem checked097 : chunk 97 = true := by decide +kernel
theorem checked098 : chunk 98 = true := by decide +kernel
theorem checked099 : chunk 99 = true := by decide +kernel
theorem checked100 : chunk 100 = true := by decide +kernel
theorem checked101 : chunk 101 = true := by decide +kernel
theorem checked102 : chunk 102 = true := by decide +kernel
theorem checked103 : chunk 103 = true := by decide +kernel

end STune.Split.Safety.OriginKinds
