import STune.Split.Safety.Replay

-- @ref LLP 0002.003#34-producers — kernel-check the local symbolic safety replay.
namespace STune.Split.Safety.Replay
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked096 : chunkCheck 96 = true := by decide +kernel
theorem checked097 : chunkCheck 97 = true := by decide +kernel
theorem checked098 : chunkCheck 98 = true := by decide +kernel
theorem checked099 : chunkCheck 99 = true := by decide +kernel
theorem checked100 : chunkCheck 100 = true := by decide +kernel
theorem checked101 : chunkCheck 101 = true := by decide +kernel
theorem checked102 : chunkCheck 102 = true := by decide +kernel
theorem checked103 : chunkCheck 103 = true := by decide +kernel

end STune.Split.Safety.Replay
