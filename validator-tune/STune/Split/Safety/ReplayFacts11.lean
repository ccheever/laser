import STune.Split.Safety.Replay

-- @ref LLP 0002.003#34-producers — kernel-check the local symbolic safety replay.
namespace STune.Split.Safety.Replay
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked088 : chunkCheck 88 = true := by decide +kernel
theorem checked089 : chunkCheck 89 = true := by decide +kernel
theorem checked090 : chunkCheck 90 = true := by decide +kernel
theorem checked091 : chunkCheck 91 = true := by decide +kernel
theorem checked092 : chunkCheck 92 = true := by decide +kernel
theorem checked093 : chunkCheck 93 = true := by decide +kernel
theorem checked094 : chunkCheck 94 = true := by decide +kernel
theorem checked095 : chunkCheck 95 = true := by decide +kernel

end STune.Split.Safety.Replay
