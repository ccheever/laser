import STune.Split.Control.ReplayFacts.G08

-- @ref LLP 0002.003#34-producers — kernel-check the next bounded group of control blocks.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_72 : replayChunk 72 = true := by decide +kernel
theorem replay_73 : replayChunk 73 = true := by decide +kernel
theorem replay_74 : replayChunk 74 = true := by decide +kernel
theorem replay_75 : replayChunk 75 = true := by decide +kernel
theorem replay_76 : replayChunk 76 = true := by decide +kernel
theorem replay_77 : replayChunk 77 = true := by decide +kernel
theorem replay_78 : replayChunk 78 = true := by decide +kernel
theorem replay_79 : replayChunk 79 = true := by decide +kernel

end STune.Split.Control
