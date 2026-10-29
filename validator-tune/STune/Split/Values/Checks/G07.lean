import STune.Split.Values.ReplayChecks

-- @ref LLP 0002.003#34-producers — bounded kernel checks of actual replay demands.
namespace STune.Split.Values
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem replay056 : replayChunk 56 = true := by decide +kernel
theorem replay057 : replayChunk 57 = true := by decide +kernel
theorem replay058 : replayChunk 58 = true := by decide +kernel
theorem replay059 : replayChunk 59 = true := by decide +kernel
theorem replay060 : replayChunk 60 = true := by decide +kernel
end STune.Split.Values
