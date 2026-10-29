import STune.Split.Safety.Replay

-- @ref LLP 0002.003#34-producers — kernel-check the local symbolic safety replay.
namespace STune.Split.Safety.Replay
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked000 : chunkCheck 0 = true := by decide +kernel
theorem checked001 : chunkCheck 1 = true := by decide +kernel
theorem checked002 : chunkCheck 2 = true := by decide +kernel
theorem checked003 : chunkCheck 3 = true := by decide +kernel
theorem checked004 : chunkCheck 4 = true := by decide +kernel
theorem checked005 : chunkCheck 5 = true := by decide +kernel
theorem checked006 : chunkCheck 6 = true := by decide +kernel
theorem checked007 : chunkCheck 7 = true := by decide +kernel

end STune.Split.Safety.Replay
