import STune.Split.Safety.OriginKinds

-- @ref LLP 0002.003#34-producers — kernel-check pointer-kind correspondence.
namespace STune.Split.Safety.OriginKinds
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked072 : chunk 72 = true := by decide +kernel
theorem checked073 : chunk 73 = true := by decide +kernel
theorem checked074 : chunk 74 = true := by decide +kernel
theorem checked075 : chunk 75 = true := by decide +kernel
theorem checked076 : chunk 76 = true := by decide +kernel
theorem checked077 : chunk 77 = true := by decide +kernel
theorem checked078 : chunk 78 = true := by decide +kernel
theorem checked079 : chunk 79 = true := by decide +kernel

end STune.Split.Safety.OriginKinds
