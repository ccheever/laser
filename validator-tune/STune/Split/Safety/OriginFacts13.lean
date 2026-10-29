import STune.Split.Safety.OriginKinds

-- @ref LLP 0002.003#34-producers — kernel-check pointer-kind correspondence.
namespace STune.Split.Safety.OriginKinds
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked104 : chunk 104 = true := by decide +kernel
theorem checked105 : chunk 105 = true := by decide +kernel
theorem checked106 : chunk 106 = true := by decide +kernel
theorem checked107 : chunk 107 = true := by decide +kernel
theorem checked108 : chunk 108 = true := by decide +kernel
theorem checked109 : chunk 109 = true := by decide +kernel
theorem checked110 : chunk 110 = true := by decide +kernel
theorem checked111 : chunk 111 = true := by decide +kernel

end STune.Split.Safety.OriginKinds
