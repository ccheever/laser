import STune.Split.Safety.Replay

-- @ref LLP 0002.003#34-producers — kernel-check the local symbolic safety replay.
namespace STune.Split.Safety.Replay
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked032 : chunkCheck 32 = true := by decide +kernel
theorem checked033 : chunkCheck 33 = true := by decide +kernel
theorem checked034 : chunkCheck 34 = true := by decide +kernel
theorem checked035 : chunkCheck 35 = true := by decide +kernel
theorem checked036 : chunkCheck 36 = true := by decide +kernel
theorem checked037 : chunkCheck 37 = true := by decide +kernel
theorem checked038 : chunkCheck 38 = true := by decide +kernel
theorem checked039 : chunkCheck 39 = true := by decide +kernel

end STune.Split.Safety.Replay
