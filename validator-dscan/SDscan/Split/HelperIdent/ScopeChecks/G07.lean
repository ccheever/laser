import SDscan.Split.HelperIdent.ScopeChecks.G06

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk056 : cleanCheck 56 = true := by decide +kernel
theorem clean_chunk057 : cleanCheck 57 = true := by decide +kernel
theorem clean_chunk058 : cleanCheck 58 = true := by decide +kernel
theorem clean_chunk059 : cleanCheck 59 = true := by decide +kernel
theorem clean_chunk060 : cleanCheck 60 = true := by decide +kernel
theorem clean_chunk061 : cleanCheck 61 = true := by decide +kernel
theorem clean_chunk062 : cleanCheck 62 = true := by decide +kernel
theorem clean_chunk063 : cleanCheck 63 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

