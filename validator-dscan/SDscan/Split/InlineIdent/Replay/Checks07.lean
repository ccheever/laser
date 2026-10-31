import SDscan.Split.InlineIdent.Replay.Checks06

-- [observed] Kernel checks over at most 64 actual replay nodes each.
-- @ref LLP 0002.003#34-producers — validate finite proposals in bounded regions.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_checked_63 : replayCheckChunk 63 = true := by decide +kernel
theorem replay_checked_64 : replayCheckChunk 64 = true := by decide +kernel
theorem replay_checked_65 : replayCheckChunk 65 = true := by decide +kernel
theorem replay_checked_66 : replayCheckChunk 66 = true := by decide +kernel
theorem replay_checked_67 : replayCheckChunk 67 = true := by decide +kernel
theorem replay_checked_68 : replayCheckChunk 68 = true := by decide +kernel
theorem replay_checked_69 : replayCheckChunk 69 = true := by decide +kernel
theorem replay_checked_70 : replayCheckChunk 70 = true := by decide +kernel
theorem replay_checked_71 : replayCheckChunk 71 = true := by decide +kernel

end SDscan.Split.InlineIdent
