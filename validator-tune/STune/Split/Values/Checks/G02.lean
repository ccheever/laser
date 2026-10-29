import STune.Split.Values.ReplayChecks

-- @ref LLP 0002.003#34-producers — bounded kernel checks of actual replay demands.
namespace STune.Split.Values
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem replay016 : replayChunk 16 = true := by decide +kernel
theorem replay017 : replayChunk 17 = true := by decide +kernel
theorem replay018 : replayChunk 18 = true := by decide +kernel
theorem replay019 : replayChunk 19 = true := by decide +kernel
theorem replay020 : replayChunk 20 = true := by decide +kernel
theorem replay021 : replayChunk 21 = true := by decide +kernel
theorem replay022 : replayChunk 22 = true := by decide +kernel
theorem replay023 : replayChunk 23 = true := by decide +kernel
end STune.Split.Values
