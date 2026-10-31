import SDscan.Split.InlineIdent.Replay.Checks03

-- [observed] Kernel checks over at most 64 actual replay nodes each.
-- @ref LLP 0002.003#34-producers — validate finite proposals in bounded regions.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_checked_36 : replayCheckChunk 36 = true := by decide +kernel
theorem replay_checked_37 : replayCheckChunk 37 = true := by decide +kernel
theorem replay_checked_38 : replayCheckChunk 38 = true := by decide +kernel
theorem replay_checked_39 : replayCheckChunk 39 = true := by decide +kernel
theorem replay_checked_40 : replayCheckChunk 40 = true := by decide +kernel
theorem replay_checked_41 : replayCheckChunk 41 = true := by decide +kernel
theorem replay_checked_42 : replayCheckChunk 42 = true := by decide +kernel
theorem replay_checked_43 : replayCheckChunk 43 = true := by decide +kernel
theorem replay_checked_44 : replayCheckChunk 44 = true := by decide +kernel

end SDscan.Split.InlineIdent
