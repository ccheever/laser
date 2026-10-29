import STune.Split.Safety.Replay

-- @ref LLP 0002.003#34-producers — kernel-check the local symbolic safety replay.
namespace STune.Split.Safety.Replay
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked056 : chunkCheck 56 = true := by decide +kernel
theorem checked057 : chunkCheck 57 = true := by decide +kernel
theorem checked058 : chunkCheck 58 = true := by decide +kernel
theorem checked059 : chunkCheck 59 = true := by decide +kernel
theorem checked060 : chunkCheck 60 = true := by decide +kernel
theorem checked061 : chunkCheck 61 = true := by decide +kernel
theorem checked062 : chunkCheck 62 = true := by decide +kernel
theorem checked063 : chunkCheck 63 = true := by decide +kernel

end STune.Split.Safety.Replay
