import STune.Split.Safety.Replay

-- @ref LLP 0002.003#34-producers — kernel-check the local symbolic safety replay.
namespace STune.Split.Safety.Replay
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked008 : chunkCheck 8 = true := by decide +kernel
theorem checked009 : chunkCheck 9 = true := by decide +kernel
theorem checked010 : chunkCheck 10 = true := by decide +kernel
theorem checked011 : chunkCheck 11 = true := by decide +kernel
theorem checked012 : chunkCheck 12 = true := by decide +kernel
theorem checked013 : chunkCheck 13 = true := by decide +kernel
theorem checked014 : chunkCheck 14 = true := by decide +kernel
theorem checked015 : chunkCheck 15 = true := by decide +kernel

end STune.Split.Safety.Replay
