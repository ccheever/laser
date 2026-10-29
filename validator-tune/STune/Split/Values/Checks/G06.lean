import STune.Split.Values.ReplayChecks

-- @ref LLP 0002.003#34-producers — bounded kernel checks of actual replay demands.
namespace STune.Split.Values
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem replay048 : replayChunk 48 = true := by decide +kernel
theorem replay049 : replayChunk 49 = true := by decide +kernel
theorem replay050 : replayChunk 50 = true := by decide +kernel
theorem replay051 : replayChunk 51 = true := by decide +kernel
theorem replay052 : replayChunk 52 = true := by decide +kernel
theorem replay053 : replayChunk 53 = true := by decide +kernel
theorem replay054 : replayChunk 54 = true := by decide +kernel
theorem replay055 : replayChunk 55 = true := by decide +kernel
end STune.Split.Values
