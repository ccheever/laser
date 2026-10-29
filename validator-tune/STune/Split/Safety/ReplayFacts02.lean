import STune.Split.Safety.Replay

-- @ref LLP 0002.003#34-producers — kernel-check the local symbolic safety replay.
namespace STune.Split.Safety.Replay
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked016 : chunkCheck 16 = true := by decide +kernel
theorem checked017 : chunkCheck 17 = true := by decide +kernel
theorem checked018 : chunkCheck 18 = true := by decide +kernel
theorem checked019 : chunkCheck 19 = true := by decide +kernel
theorem checked020 : chunkCheck 20 = true := by decide +kernel
theorem checked021 : chunkCheck 21 = true := by decide +kernel
theorem checked022 : chunkCheck 22 = true := by decide +kernel
theorem checked023 : chunkCheck 23 = true := by decide +kernel

end STune.Split.Safety.Replay
