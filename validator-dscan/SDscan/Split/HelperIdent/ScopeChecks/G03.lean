import SDscan.Split.HelperIdent.ScopeChecks.G02

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk024 : cleanCheck 24 = true := by decide +kernel
theorem clean_chunk025 : cleanCheck 25 = true := by decide +kernel
theorem clean_chunk026 : cleanCheck 26 = true := by decide +kernel
theorem clean_chunk027 : cleanCheck 27 = true := by decide +kernel
theorem clean_chunk028 : cleanCheck 28 = true := by decide +kernel
theorem clean_chunk029 : cleanCheck 29 = true := by decide +kernel
theorem clean_chunk030 : cleanCheck 30 = true := by decide +kernel
theorem clean_chunk031 : cleanCheck 31 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

