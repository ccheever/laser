import SDscan.Split.InlineIdent.Replay.Check

-- [observed] Kernel checks over at most 64 actual replay nodes each.
-- @ref LLP 0002.003#34-producers — validate finite proposals in bounded regions.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_checked_00 : replayCheckChunk 0 = true := by decide +kernel
theorem replay_checked_01 : replayCheckChunk 1 = true := by decide +kernel
theorem replay_checked_02 : replayCheckChunk 2 = true := by decide +kernel
theorem replay_checked_03 : replayCheckChunk 3 = true := by decide +kernel
theorem replay_checked_04 : replayCheckChunk 4 = true := by decide +kernel
theorem replay_checked_05 : replayCheckChunk 5 = true := by decide +kernel
theorem replay_checked_06 : replayCheckChunk 6 = true := by decide +kernel
theorem replay_checked_07 : replayCheckChunk 7 = true := by decide +kernel
theorem replay_checked_08 : replayCheckChunk 8 = true := by decide +kernel

end SDscan.Split.InlineIdent
