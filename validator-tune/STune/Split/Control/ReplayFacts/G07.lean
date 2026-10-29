import STune.Split.Control.ReplayFacts.G06

-- @ref LLP 0002.003#34-producers — kernel-check the next bounded group of control blocks.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_56 : replayChunk 56 = true := by decide +kernel
theorem replay_57 : replayChunk 57 = true := by decide +kernel
theorem replay_58 : replayChunk 58 = true := by decide +kernel
theorem replay_59 : replayChunk 59 = true := by decide +kernel
theorem replay_60 : replayChunk 60 = true := by decide +kernel
theorem replay_61 : replayChunk 61 = true := by decide +kernel
theorem replay_62 : replayChunk 62 = true := by decide +kernel
theorem replay_63 : replayChunk 63 = true := by decide +kernel

end STune.Split.Control
