import STune.Split.Control.ReplayFacts.G04

-- @ref LLP 0002.003#34-producers — kernel-check the next bounded group of control blocks.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_40 : replayChunk 40 = true := by decide +kernel
theorem replay_41 : replayChunk 41 = true := by decide +kernel
theorem replay_42 : replayChunk 42 = true := by decide +kernel
theorem replay_43 : replayChunk 43 = true := by decide +kernel
theorem replay_44 : replayChunk 44 = true := by decide +kernel
theorem replay_45 : replayChunk 45 = true := by decide +kernel
theorem replay_46 : replayChunk 46 = true := by decide +kernel
theorem replay_47 : replayChunk 47 = true := by decide +kernel

end STune.Split.Control
