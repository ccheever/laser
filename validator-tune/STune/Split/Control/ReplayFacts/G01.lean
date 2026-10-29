import STune.Split.Control.ReplayFacts.G00

-- @ref LLP 0002.003#34-producers — kernel-check the next bounded group of control blocks.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_8 : replayChunk 8 = true := by decide +kernel
theorem replay_9 : replayChunk 9 = true := by decide +kernel
theorem replay_10 : replayChunk 10 = true := by decide +kernel
theorem replay_11 : replayChunk 11 = true := by decide +kernel
theorem replay_12 : replayChunk 12 = true := by decide +kernel
theorem replay_13 : replayChunk 13 = true := by decide +kernel
theorem replay_14 : replayChunk 14 = true := by decide +kernel
theorem replay_15 : replayChunk 15 = true := by decide +kernel

end STune.Split.Control
