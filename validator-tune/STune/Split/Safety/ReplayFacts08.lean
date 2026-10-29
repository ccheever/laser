import STune.Split.Safety.Replay

-- @ref LLP 0002.003#34-producers — kernel-check the local symbolic safety replay.
namespace STune.Split.Safety.Replay
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked064 : chunkCheck 64 = true := by decide +kernel
theorem checked065 : chunkCheck 65 = true := by decide +kernel
theorem checked066 : chunkCheck 66 = true := by decide +kernel
theorem checked067 : chunkCheck 67 = true := by decide +kernel
theorem checked068 : chunkCheck 68 = true := by decide +kernel
theorem checked069 : chunkCheck 69 = true := by decide +kernel
theorem checked070 : chunkCheck 70 = true := by decide +kernel
theorem checked071 : chunkCheck 71 = true := by decide +kernel

end STune.Split.Safety.Replay
