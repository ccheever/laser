import STune.Split.Control.ReplayFacts.G03

-- @ref LLP 0002.003#34-producers — kernel-check the next bounded group of control blocks.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_32 : replayChunk 32 = true := by decide +kernel
theorem replay_33 : replayChunk 33 = true := by decide +kernel
theorem replay_34 : replayChunk 34 = true := by decide +kernel
theorem replay_35 : replayChunk 35 = true := by decide +kernel
theorem replay_36 : replayChunk 36 = true := by decide +kernel
theorem replay_37 : replayChunk 37 = true := by decide +kernel
theorem replay_38 : replayChunk 38 = true := by decide +kernel
theorem replay_39 : replayChunk 39 = true := by decide +kernel

end STune.Split.Control
