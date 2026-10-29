import STune.Split.Values.ReplayChecks

-- @ref LLP 0002.003#34-producers — bounded kernel checks of actual replay demands.
namespace STune.Split.Values
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem replay032 : replayChunk 32 = true := by decide +kernel
theorem replay033 : replayChunk 33 = true := by decide +kernel
theorem replay034 : replayChunk 34 = true := by decide +kernel
theorem replay035 : replayChunk 35 = true := by decide +kernel
theorem replay036 : replayChunk 36 = true := by decide +kernel
theorem replay037 : replayChunk 37 = true := by decide +kernel
theorem replay038 : replayChunk 38 = true := by decide +kernel
theorem replay039 : replayChunk 39 = true := by decide +kernel
end STune.Split.Values
