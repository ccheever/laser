import STune.Split.Control.ReplayFacts.G12

-- @ref LLP 0002.003#34-producers — kernel-check the next bounded group of control blocks.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_104 : replayChunk 104 = true := by decide +kernel
theorem replay_105 : replayChunk 105 = true := by decide +kernel
theorem replay_106 : replayChunk 106 = true := by decide +kernel
theorem replay_107 : replayChunk 107 = true := by decide +kernel
theorem replay_108 : replayChunk 108 = true := by decide +kernel
theorem replay_109 : replayChunk 109 = true := by decide +kernel
theorem replay_110 : replayChunk 110 = true := by decide +kernel
theorem replay_111 : replayChunk 111 = true := by decide +kernel

end STune.Split.Control
