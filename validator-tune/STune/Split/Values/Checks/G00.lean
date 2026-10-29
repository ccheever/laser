import STune.Split.Values.ReplayChecks

-- @ref LLP 0002.003#34-producers — bounded kernel checks of actual replay demands.
namespace STune.Split.Values
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem replay000 : replayChunk 0 = true := by decide +kernel
theorem replay001 : replayChunk 1 = true := by decide +kernel
theorem replay002 : replayChunk 2 = true := by decide +kernel
theorem replay003 : replayChunk 3 = true := by decide +kernel
theorem replay004 : replayChunk 4 = true := by decide +kernel
theorem replay005 : replayChunk 5 = true := by decide +kernel
theorem replay006 : replayChunk 6 = true := by decide +kernel
theorem replay007 : replayChunk 7 = true := by decide +kernel
end STune.Split.Values
