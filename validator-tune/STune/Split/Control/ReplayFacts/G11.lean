import STune.Split.Control.ReplayFacts.G10

-- @ref LLP 0002.003#34-producers — kernel-check the next bounded group of control blocks.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_88 : replayChunk 88 = true := by decide +kernel
theorem replay_89 : replayChunk 89 = true := by decide +kernel
theorem replay_90 : replayChunk 90 = true := by decide +kernel
theorem replay_91 : replayChunk 91 = true := by decide +kernel
theorem replay_92 : replayChunk 92 = true := by decide +kernel
theorem replay_93 : replayChunk 93 = true := by decide +kernel
theorem replay_94 : replayChunk 94 = true := by decide +kernel
theorem replay_95 : replayChunk 95 = true := by decide +kernel

end STune.Split.Control
