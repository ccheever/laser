import STune.Split.Control.ReplayFacts.G11

-- @ref LLP 0002.003#34-producers — kernel-check the next bounded group of control blocks.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_96 : replayChunk 96 = true := by decide +kernel
theorem replay_97 : replayChunk 97 = true := by decide +kernel
theorem replay_98 : replayChunk 98 = true := by decide +kernel
theorem replay_99 : replayChunk 99 = true := by decide +kernel
theorem replay_100 : replayChunk 100 = true := by decide +kernel
theorem replay_101 : replayChunk 101 = true := by decide +kernel
theorem replay_102 : replayChunk 102 = true := by decide +kernel
theorem replay_103 : replayChunk 103 = true := by decide +kernel

end STune.Split.Control
