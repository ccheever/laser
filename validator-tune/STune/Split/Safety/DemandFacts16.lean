import STune.Split.Safety.Local

-- @ref LLP 0002.003#34-producers — kernel-check the proposed safety demands.
namespace STune.Split.Safety.Local
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked128 : chunkCheck 128 = true := by decide +kernel
theorem checked129 : chunkCheck 129 = true := by decide +kernel
theorem checked130 : chunkCheck 130 = true := by decide +kernel
theorem checked131 : chunkCheck 131 = true := by decide +kernel
theorem checked132 : chunkCheck 132 = true := by decide +kernel
theorem checked133 : chunkCheck 133 = true := by decide +kernel
theorem checked134 : chunkCheck 134 = true := by decide +kernel

end STune.Split.Safety.Local
