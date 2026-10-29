import STune.Split.Safety.Live

-- @ref LLP 0002.003#34-producers — kernel-check direct semantic support demands.
namespace STune.Split.Safety.Live
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked064 : chunk 64 = true := by decide +kernel
theorem checked065 : chunk 65 = true := by decide +kernel
theorem checked066 : chunk 66 = true := by decide +kernel
theorem checked067 : chunk 67 = true := by decide +kernel
theorem checked068 : chunk 68 = true := by decide +kernel
theorem checked069 : chunk 69 = true := by decide +kernel
theorem checked070 : chunk 70 = true := by decide +kernel
theorem checked071 : chunk 71 = true := by decide +kernel

end STune.Split.Safety.Live
