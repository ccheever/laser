import STune.Split.Safety.Replay

-- @ref LLP 0002.003#34-producers — kernel-check the local symbolic safety replay.
namespace STune.Split.Safety.Replay
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked040 : chunkCheck 40 = true := by decide +kernel
theorem checked041 : chunkCheck 41 = true := by decide +kernel
theorem checked042 : chunkCheck 42 = true := by decide +kernel
theorem checked043 : chunkCheck 43 = true := by decide +kernel
theorem checked044 : chunkCheck 44 = true := by decide +kernel
theorem checked045 : chunkCheck 45 = true := by decide +kernel
theorem checked046 : chunkCheck 46 = true := by decide +kernel
theorem checked047 : chunkCheck 47 = true := by decide +kernel

end STune.Split.Safety.Replay
