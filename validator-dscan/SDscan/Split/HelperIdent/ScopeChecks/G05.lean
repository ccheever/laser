import SDscan.Split.HelperIdent.ScopeChecks.G04

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk040 : cleanCheck 40 = true := by decide +kernel
theorem clean_chunk041 : cleanCheck 41 = true := by decide +kernel
theorem clean_chunk042 : cleanCheck 42 = true := by decide +kernel
theorem clean_chunk043 : cleanCheck 43 = true := by decide +kernel
theorem clean_chunk044 : cleanCheck 44 = true := by decide +kernel
theorem clean_chunk045 : cleanCheck 45 = true := by decide +kernel
theorem clean_chunk046 : cleanCheck 46 = true := by decide +kernel
theorem clean_chunk047 : cleanCheck 47 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

