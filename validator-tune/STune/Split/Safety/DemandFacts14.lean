import STune.Split.Safety.Local

-- @ref LLP 0002.003#34-producers — kernel-check the proposed safety demands.
namespace STune.Split.Safety.Local
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked112 : chunkCheck 112 = true := by decide +kernel
theorem checked113 : chunkCheck 113 = true := by decide +kernel
theorem checked114 : chunkCheck 114 = true := by decide +kernel
theorem checked115 : chunkCheck 115 = true := by decide +kernel
theorem checked116 : chunkCheck 116 = true := by decide +kernel
theorem checked117 : chunkCheck 117 = true := by decide +kernel
theorem checked118 : chunkCheck 118 = true := by decide +kernel
theorem checked119 : chunkCheck 119 = true := by decide +kernel

end STune.Split.Safety.Local
