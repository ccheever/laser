import SDscan.Split.InlineIdent.Replay.Checks05

-- [observed] Kernel checks over at most 64 actual replay nodes each.
-- @ref LLP 0002.003#34-producers — validate finite proposals in bounded regions.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_checked_54 : replayCheckChunk 54 = true := by decide +kernel
theorem replay_checked_55 : replayCheckChunk 55 = true := by decide +kernel
theorem replay_checked_56 : replayCheckChunk 56 = true := by decide +kernel
theorem replay_checked_57 : replayCheckChunk 57 = true := by decide +kernel
theorem replay_checked_58 : replayCheckChunk 58 = true := by decide +kernel
theorem replay_checked_59 : replayCheckChunk 59 = true := by decide +kernel
theorem replay_checked_60 : replayCheckChunk 60 = true := by decide +kernel
theorem replay_checked_61 : replayCheckChunk 61 = true := by decide +kernel
theorem replay_checked_62 : replayCheckChunk 62 = true := by decide +kernel

end SDscan.Split.InlineIdent
