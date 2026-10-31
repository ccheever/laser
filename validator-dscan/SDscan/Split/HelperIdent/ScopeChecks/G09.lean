import SDscan.Split.HelperIdent.ScopeChecks.G08

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk072 : cleanCheck 72 = true := by decide +kernel
theorem clean_chunk073 : cleanCheck 73 = true := by decide +kernel
theorem clean_chunk074 : cleanCheck 74 = true := by decide +kernel
theorem clean_chunk075 : cleanCheck 75 = true := by decide +kernel
theorem clean_chunk076 : cleanCheck 76 = true := by decide +kernel
theorem clean_chunk077 : cleanCheck 77 = true := by decide +kernel
theorem clean_chunk078 : cleanCheck 78 = true := by decide +kernel
theorem clean_chunk079 : cleanCheck 79 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

