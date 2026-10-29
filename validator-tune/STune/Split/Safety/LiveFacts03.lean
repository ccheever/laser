import STune.Split.Safety.Live

-- @ref LLP 0002.003#34-producers — kernel-check direct semantic support demands.
namespace STune.Split.Safety.Live
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked024 : chunk 24 = true := by decide +kernel
theorem checked025 : chunk 25 = true := by decide +kernel
theorem checked026 : chunk 26 = true := by decide +kernel
theorem checked027 : chunk 27 = true := by decide +kernel
theorem checked028 : chunk 28 = true := by decide +kernel
theorem checked029 : chunk 29 = true := by decide +kernel
theorem checked030 : chunk 30 = true := by decide +kernel
theorem checked031 : chunk 31 = true := by decide +kernel

end STune.Split.Safety.Live
