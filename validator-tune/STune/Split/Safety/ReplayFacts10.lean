import STune.Split.Safety.Replay

-- @ref LLP 0002.003#34-producers — kernel-check the local symbolic safety replay.
namespace STune.Split.Safety.Replay
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked080 : chunkCheck 80 = true := by decide +kernel
theorem checked081 : chunkCheck 81 = true := by decide +kernel
theorem checked082 : chunkCheck 82 = true := by decide +kernel
theorem checked083 : chunkCheck 83 = true := by decide +kernel
theorem checked084 : chunkCheck 84 = true := by decide +kernel
theorem checked085 : chunkCheck 85 = true := by decide +kernel
theorem checked086 : chunkCheck 86 = true := by decide +kernel
theorem checked087 : chunkCheck 87 = true := by decide +kernel

end STune.Split.Safety.Replay
