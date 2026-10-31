import SDscan.Split.HelperIdent.ScopeChecks.G05

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk048 : cleanCheck 48 = true := by decide +kernel
theorem clean_chunk049 : cleanCheck 49 = true := by decide +kernel
theorem clean_chunk050 : cleanCheck 50 = true := by decide +kernel
theorem clean_chunk051 : cleanCheck 51 = true := by decide +kernel
theorem clean_chunk052 : cleanCheck 52 = true := by decide +kernel
theorem clean_chunk053 : cleanCheck 53 = true := by decide +kernel
theorem clean_chunk054 : cleanCheck 54 = true := by decide +kernel
theorem clean_chunk055 : cleanCheck 55 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

