import STune.Split.Control.ReplayFacts.G05

-- @ref LLP 0002.003#34-producers — kernel-check the next bounded group of control blocks.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_48 : replayChunk 48 = true := by decide +kernel
theorem replay_49 : replayChunk 49 = true := by decide +kernel
theorem replay_50 : replayChunk 50 = true := by decide +kernel
theorem replay_51 : replayChunk 51 = true := by decide +kernel
theorem replay_52 : replayChunk 52 = true := by decide +kernel
theorem replay_53 : replayChunk 53 = true := by decide +kernel
theorem replay_54 : replayChunk 54 = true := by decide +kernel
theorem replay_55 : replayChunk 55 = true := by decide +kernel

end STune.Split.Control
