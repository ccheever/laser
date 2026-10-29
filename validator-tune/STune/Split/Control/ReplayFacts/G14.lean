import STune.Split.Control.ReplayFacts.G13

-- @ref LLP 0002.003#34-producers — kernel-check the next bounded group of control blocks.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_112 : replayChunk 112 = true := by decide +kernel
theorem replay_113 : replayChunk 113 = true := by decide +kernel
theorem replay_114 : replayChunk 114 = true := by decide +kernel
theorem replay_115 : replayChunk 115 = true := by decide +kernel
theorem replay_116 : replayChunk 116 = true := by decide +kernel
theorem replay_117 : replayChunk 117 = true := by decide +kernel
theorem replay_118 : replayChunk 118 = true := by decide +kernel
theorem replay_119 : replayChunk 119 = true := by decide +kernel

end STune.Split.Control
