import STune.Split.Values.ReplayChecks

-- @ref LLP 0002.003#34-producers — bounded kernel checks of actual replay demands.
namespace STune.Split.Values
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem replay040 : replayChunk 40 = true := by decide +kernel
theorem replay041 : replayChunk 41 = true := by decide +kernel
theorem replay042 : replayChunk 42 = true := by decide +kernel
theorem replay043 : replayChunk 43 = true := by decide +kernel
theorem replay044 : replayChunk 44 = true := by decide +kernel
theorem replay045 : replayChunk 45 = true := by decide +kernel
theorem replay046 : replayChunk 46 = true := by decide +kernel
theorem replay047 : replayChunk 47 = true := by decide +kernel
end STune.Split.Values
