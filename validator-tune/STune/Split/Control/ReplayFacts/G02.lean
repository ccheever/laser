import STune.Split.Control.ReplayFacts.G01

-- @ref LLP 0002.003#34-producers — kernel-check the next bounded group of control blocks.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_16 : replayChunk 16 = true := by decide +kernel
theorem replay_17 : replayChunk 17 = true := by decide +kernel
theorem replay_18 : replayChunk 18 = true := by decide +kernel
theorem replay_19 : replayChunk 19 = true := by decide +kernel
theorem replay_20 : replayChunk 20 = true := by decide +kernel
theorem replay_21 : replayChunk 21 = true := by decide +kernel
theorem replay_22 : replayChunk 22 = true := by decide +kernel
theorem replay_23 : replayChunk 23 = true := by decide +kernel

end STune.Split.Control
