import SDscan.Split.HelperIdent.ScopeShape

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk000 : cleanCheck 0 = true := by decide +kernel
theorem clean_chunk001 : cleanCheck 1 = true := by decide +kernel
theorem clean_chunk002 : cleanCheck 2 = true := by decide +kernel
theorem clean_chunk003 : cleanCheck 3 = true := by decide +kernel
theorem clean_chunk004 : cleanCheck 4 = true := by decide +kernel
theorem clean_chunk005 : cleanCheck 5 = true := by decide +kernel
theorem clean_chunk006 : cleanCheck 6 = true := by decide +kernel
theorem clean_chunk007 : cleanCheck 7 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

