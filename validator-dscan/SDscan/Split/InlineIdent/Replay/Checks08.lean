import SDscan.Split.InlineIdent.Replay.Checks07

-- [observed] Kernel checks over at most 64 actual replay nodes each.
-- @ref LLP 0002.003#34-producers — validate finite proposals in bounded regions.
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem replay_checked_72 : replayCheckChunk 72 = true := by decide +kernel

end SDscan.Split.InlineIdent
