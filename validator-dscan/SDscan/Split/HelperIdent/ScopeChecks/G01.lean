import SDscan.Split.HelperIdent.ScopeChecks.G00

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk008 : cleanCheck 8 = true := by decide +kernel
theorem clean_chunk009 : cleanCheck 9 = true := by decide +kernel
theorem clean_chunk010 : cleanCheck 10 = true := by decide +kernel
theorem clean_chunk011 : cleanCheck 11 = true := by decide +kernel
theorem clean_chunk012 : cleanCheck 12 = true := by decide +kernel
theorem clean_chunk013 : cleanCheck 13 = true := by decide +kernel
theorem clean_chunk014 : cleanCheck 14 = true := by decide +kernel
theorem clean_chunk015 : cleanCheck 15 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

