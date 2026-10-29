import STune.Split.Control.ReplayFacts.G07

-- @ref LLP 0002.003#34-producers — kernel-check the next bounded group of control blocks.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_64 : replayChunk 64 = true := by decide +kernel
theorem replay_65 : replayChunk 65 = true := by decide +kernel
theorem replay_66 : replayChunk 66 = true := by decide +kernel
theorem replay_67 : replayChunk 67 = true := by decide +kernel
theorem replay_68 : replayChunk 68 = true := by decide +kernel
theorem replay_69 : replayChunk 69 = true := by decide +kernel
theorem replay_70 : replayChunk 70 = true := by decide +kernel
theorem replay_71 : replayChunk 71 = true := by decide +kernel

end STune.Split.Control
