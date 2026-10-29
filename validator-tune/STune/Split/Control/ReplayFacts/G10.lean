import STune.Split.Control.ReplayFacts.G09

-- @ref LLP 0002.003#34-producers — kernel-check the next bounded group of control blocks.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_80 : replayChunk 80 = true := by decide +kernel
theorem replay_81 : replayChunk 81 = true := by decide +kernel
theorem replay_82 : replayChunk 82 = true := by decide +kernel
theorem replay_83 : replayChunk 83 = true := by decide +kernel
theorem replay_84 : replayChunk 84 = true := by decide +kernel
theorem replay_85 : replayChunk 85 = true := by decide +kernel
theorem replay_86 : replayChunk 86 = true := by decide +kernel
theorem replay_87 : replayChunk 87 = true := by decide +kernel

end STune.Split.Control
