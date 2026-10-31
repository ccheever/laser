import SDscan.Split.HelperIdent.ScopeChecks.G07

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk064 : cleanCheck 64 = true := by decide +kernel
theorem clean_chunk065 : cleanCheck 65 = true := by decide +kernel
theorem clean_chunk066 : cleanCheck 66 = true := by decide +kernel
theorem clean_chunk067 : cleanCheck 67 = true := by decide +kernel
theorem clean_chunk068 : cleanCheck 68 = true := by decide +kernel
theorem clean_chunk069 : cleanCheck 69 = true := by decide +kernel
theorem clean_chunk070 : cleanCheck 70 = true := by decide +kernel
theorem clean_chunk071 : cleanCheck 71 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

