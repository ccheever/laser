import STune.Split.Safety.Replay

-- @ref LLP 0002.003#34-producers — kernel-check the local symbolic safety replay.
namespace STune.Split.Safety.Replay
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked072 : chunkCheck 72 = true := by decide +kernel
theorem checked073 : chunkCheck 73 = true := by decide +kernel
theorem checked074 : chunkCheck 74 = true := by decide +kernel
theorem checked075 : chunkCheck 75 = true := by decide +kernel
theorem checked076 : chunkCheck 76 = true := by decide +kernel
theorem checked077 : chunkCheck 77 = true := by decide +kernel
theorem checked078 : chunkCheck 78 = true := by decide +kernel
theorem checked079 : chunkCheck 79 = true := by decide +kernel

end STune.Split.Safety.Replay
