import STune.Split.Control.ReplayFacts.G02

-- @ref LLP 0002.003#34-producers — kernel-check the next bounded group of control blocks.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_24 : replayChunk 24 = true := by decide +kernel
theorem replay_25 : replayChunk 25 = true := by decide +kernel
theorem replay_26 : replayChunk 26 = true := by decide +kernel
theorem replay_27 : replayChunk 27 = true := by decide +kernel
theorem replay_28 : replayChunk 28 = true := by decide +kernel
theorem replay_29 : replayChunk 29 = true := by decide +kernel
theorem replay_30 : replayChunk 30 = true := by decide +kernel
theorem replay_31 : replayChunk 31 = true := by decide +kernel

end STune.Split.Control
