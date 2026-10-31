import SDscan.Split.HelperIdent.ScopeChecks.G13

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk112 : cleanCheck 112 = true := by decide +kernel
theorem clean_chunk113 : cleanCheck 113 = true := by decide +kernel
theorem clean_chunk114 : cleanCheck 114 = true := by decide +kernel
theorem clean_chunk115 : cleanCheck 115 = true := by decide +kernel
theorem clean_chunk116 : cleanCheck 116 = true := by decide +kernel
theorem clean_chunk117 : cleanCheck 117 = true := by decide +kernel
theorem clean_chunk118 : cleanCheck 118 = true := by decide +kernel
theorem clean_chunk119 : cleanCheck 119 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

