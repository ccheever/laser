import SDscan.Split.InlineIdent.Replay.Checks00

-- [observed] Kernel checks over at most 64 actual replay nodes each.
-- @ref LLP 0002.003#34-producers — validate finite proposals in bounded regions.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_checked_09 : replayCheckChunk 9 = true := by decide +kernel
theorem replay_checked_10 : replayCheckChunk 10 = true := by decide +kernel
theorem replay_checked_11 : replayCheckChunk 11 = true := by decide +kernel
theorem replay_checked_12 : replayCheckChunk 12 = true := by decide +kernel
theorem replay_checked_13 : replayCheckChunk 13 = true := by decide +kernel
theorem replay_checked_14 : replayCheckChunk 14 = true := by decide +kernel
theorem replay_checked_15 : replayCheckChunk 15 = true := by decide +kernel
theorem replay_checked_16 : replayCheckChunk 16 = true := by decide +kernel
theorem replay_checked_17 : replayCheckChunk 17 = true := by decide +kernel

end SDscan.Split.InlineIdent
