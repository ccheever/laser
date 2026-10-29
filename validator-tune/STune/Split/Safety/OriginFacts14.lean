import STune.Split.Safety.OriginKinds

-- @ref LLP 0002.003#34-producers — kernel-check pointer-kind correspondence.
namespace STune.Split.Safety.OriginKinds
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked112 : chunk 112 = true := by decide +kernel
theorem checked113 : chunk 113 = true := by decide +kernel
theorem checked114 : chunk 114 = true := by decide +kernel
theorem checked115 : chunk 115 = true := by decide +kernel
theorem checked116 : chunk 116 = true := by decide +kernel
theorem checked117 : chunk 117 = true := by decide +kernel
theorem checked118 : chunk 118 = true := by decide +kernel
theorem checked119 : chunk 119 = true := by decide +kernel

end STune.Split.Safety.OriginKinds
