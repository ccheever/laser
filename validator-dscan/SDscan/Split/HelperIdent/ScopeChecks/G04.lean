import SDscan.Split.HelperIdent.ScopeChecks.G03

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk032 : cleanCheck 32 = true := by decide +kernel
theorem clean_chunk033 : cleanCheck 33 = true := by decide +kernel
theorem clean_chunk034 : cleanCheck 34 = true := by decide +kernel
theorem clean_chunk035 : cleanCheck 35 = true := by decide +kernel
theorem clean_chunk036 : cleanCheck 36 = true := by decide +kernel
theorem clean_chunk037 : cleanCheck 37 = true := by decide +kernel
theorem clean_chunk038 : cleanCheck 38 = true := by decide +kernel
theorem clean_chunk039 : cleanCheck 39 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

