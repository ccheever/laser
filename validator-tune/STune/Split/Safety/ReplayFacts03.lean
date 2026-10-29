import STune.Split.Safety.Replay

-- @ref LLP 0002.003#34-producers — kernel-check the local symbolic safety replay.
namespace STune.Split.Safety.Replay
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked024 : chunkCheck 24 = true := by decide +kernel
theorem checked025 : chunkCheck 25 = true := by decide +kernel
theorem checked026 : chunkCheck 26 = true := by decide +kernel
theorem checked027 : chunkCheck 27 = true := by decide +kernel
theorem checked028 : chunkCheck 28 = true := by decide +kernel
theorem checked029 : chunkCheck 29 = true := by decide +kernel
theorem checked030 : chunkCheck 30 = true := by decide +kernel
theorem checked031 : chunkCheck 31 = true := by decide +kernel

end STune.Split.Safety.Replay
