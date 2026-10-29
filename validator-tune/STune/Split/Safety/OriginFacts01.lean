import STune.Split.Safety.OriginKinds

-- @ref LLP 0002.003#34-producers — kernel-check pointer-kind correspondence.
namespace STune.Split.Safety.OriginKinds
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked008 : chunk 8 = true := by decide +kernel
theorem checked009 : chunk 9 = true := by decide +kernel
theorem checked010 : chunk 10 = true := by decide +kernel
theorem checked011 : chunk 11 = true := by decide +kernel
theorem checked012 : chunk 12 = true := by decide +kernel
theorem checked013 : chunk 13 = true := by decide +kernel
theorem checked014 : chunk 14 = true := by decide +kernel
theorem checked015 : chunk 15 = true := by decide +kernel

end STune.Split.Safety.OriginKinds
