import STune.Split.Control.ReplayFacts.G14

-- @ref LLP 0002.003#34-producers — kernel-check the next bounded group of control blocks.
namespace STune.Split.Control
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_120 : replayChunk 120 = true := by decide +kernel

end STune.Split.Control
