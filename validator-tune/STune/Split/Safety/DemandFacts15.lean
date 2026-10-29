import STune.Split.Safety.Local

-- @ref LLP 0002.003#34-producers — kernel-check the proposed safety demands.
namespace STune.Split.Safety.Local
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked120 : chunkCheck 120 = true := by decide +kernel
theorem checked121 : chunkCheck 121 = true := by decide +kernel
theorem checked122 : chunkCheck 122 = true := by decide +kernel
theorem checked123 : chunkCheck 123 = true := by decide +kernel
theorem checked124 : chunkCheck 124 = true := by decide +kernel
theorem checked125 : chunkCheck 125 = true := by decide +kernel
theorem checked126 : chunkCheck 126 = true := by decide +kernel
theorem checked127 : chunkCheck 127 = true := by decide +kernel

end STune.Split.Safety.Local
