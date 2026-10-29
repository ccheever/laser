import STune.Split.Safety.Replay

-- @ref LLP 0002.003#34-producers — kernel-check the local symbolic safety replay.
namespace STune.Split.Safety.Replay
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked048 : chunkCheck 48 = true := by decide +kernel
theorem checked049 : chunkCheck 49 = true := by decide +kernel
theorem checked050 : chunkCheck 50 = true := by decide +kernel
theorem checked051 : chunkCheck 51 = true := by decide +kernel
theorem checked052 : chunkCheck 52 = true := by decide +kernel
theorem checked053 : chunkCheck 53 = true := by decide +kernel
theorem checked054 : chunkCheck 54 = true := by decide +kernel
theorem checked055 : chunkCheck 55 = true := by decide +kernel

end STune.Split.Safety.Replay
