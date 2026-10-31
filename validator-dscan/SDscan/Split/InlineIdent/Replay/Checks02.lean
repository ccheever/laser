import SDscan.Split.InlineIdent.Replay.Checks01

-- [observed] Kernel checks over at most 64 actual replay nodes each.
-- @ref LLP 0002.003#34-producers — validate finite proposals in bounded regions.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_checked_18 : replayCheckChunk 18 = true := by decide +kernel
theorem replay_checked_19 : replayCheckChunk 19 = true := by decide +kernel
theorem replay_checked_20 : replayCheckChunk 20 = true := by decide +kernel
theorem replay_checked_21 : replayCheckChunk 21 = true := by decide +kernel
theorem replay_checked_22 : replayCheckChunk 22 = true := by decide +kernel
theorem replay_checked_23 : replayCheckChunk 23 = true := by decide +kernel
theorem replay_checked_24 : replayCheckChunk 24 = true := by decide +kernel
theorem replay_checked_25 : replayCheckChunk 25 = true := by decide +kernel
theorem replay_checked_26 : replayCheckChunk 26 = true := by decide +kernel

end SDscan.Split.InlineIdent
