import SDscan.Split.InlineIdent.Replay.Checks02

-- [observed] Kernel checks over at most 64 actual replay nodes each.
-- @ref LLP 0002.003#34-producers — validate finite proposals in bounded regions.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_checked_27 : replayCheckChunk 27 = true := by decide +kernel
theorem replay_checked_28 : replayCheckChunk 28 = true := by decide +kernel
theorem replay_checked_29 : replayCheckChunk 29 = true := by decide +kernel
theorem replay_checked_30 : replayCheckChunk 30 = true := by decide +kernel
theorem replay_checked_31 : replayCheckChunk 31 = true := by decide +kernel
theorem replay_checked_32 : replayCheckChunk 32 = true := by decide +kernel
theorem replay_checked_33 : replayCheckChunk 33 = true := by decide +kernel
theorem replay_checked_34 : replayCheckChunk 34 = true := by decide +kernel
theorem replay_checked_35 : replayCheckChunk 35 = true := by decide +kernel

end SDscan.Split.InlineIdent
