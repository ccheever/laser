import STune.Split.Safety.Replay

-- @ref LLP 0002.003#34-producers — kernel-check the local symbolic safety replay.
namespace STune.Split.Safety.Replay
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked104 : chunkCheck 104 = true := by decide +kernel
theorem checked105 : chunkCheck 105 = true := by decide +kernel
theorem checked106 : chunkCheck 106 = true := by decide +kernel
theorem checked107 : chunkCheck 107 = true := by decide +kernel
theorem checked108 : chunkCheck 108 = true := by decide +kernel
theorem checked109 : chunkCheck 109 = true := by decide +kernel
theorem checked110 : chunkCheck 110 = true := by decide +kernel
theorem checked111 : chunkCheck 111 = true := by decide +kernel

end STune.Split.Safety.Replay
