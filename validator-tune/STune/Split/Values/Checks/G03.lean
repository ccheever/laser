import STune.Split.Values.ReplayChecks

-- @ref LLP 0002.003#34-producers — bounded kernel checks of actual replay demands.
namespace STune.Split.Values
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem replay024 : replayChunk 24 = true := by decide +kernel
theorem replay025 : replayChunk 25 = true := by decide +kernel
theorem replay026 : replayChunk 26 = true := by decide +kernel
theorem replay027 : replayChunk 27 = true := by decide +kernel
theorem replay028 : replayChunk 28 = true := by decide +kernel
theorem replay029 : replayChunk 29 = true := by decide +kernel
theorem replay030 : replayChunk 30 = true := by decide +kernel
theorem replay031 : replayChunk 31 = true := by decide +kernel
end STune.Split.Values
