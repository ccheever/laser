import STune.Split.Values.ReplayChecks

-- @ref LLP 0002.003#34-producers — bounded kernel checks of actual replay demands.
namespace STune.Split.Values
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem replay008 : replayChunk 8 = true := by decide +kernel
theorem replay009 : replayChunk 9 = true := by decide +kernel
theorem replay010 : replayChunk 10 = true := by decide +kernel
theorem replay011 : replayChunk 11 = true := by decide +kernel
theorem replay012 : replayChunk 12 = true := by decide +kernel
theorem replay013 : replayChunk 13 = true := by decide +kernel
theorem replay014 : replayChunk 14 = true := by decide +kernel
theorem replay015 : replayChunk 15 = true := by decide +kernel
end STune.Split.Values
