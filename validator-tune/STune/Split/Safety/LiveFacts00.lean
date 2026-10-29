import STune.Split.Safety.Live

-- @ref LLP 0002.003#34-producers — kernel-check direct semantic support demands.
namespace STune.Split.Safety.Live
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked000 : chunk 0 = true := by decide +kernel
theorem checked001 : chunk 1 = true := by decide +kernel
theorem checked002 : chunk 2 = true := by decide +kernel
theorem checked003 : chunk 3 = true := by decide +kernel
theorem checked004 : chunk 4 = true := by decide +kernel
theorem checked005 : chunk 5 = true := by decide +kernel
theorem checked006 : chunk 6 = true := by decide +kernel
theorem checked007 : chunk 7 = true := by decide +kernel

end STune.Split.Safety.Live
