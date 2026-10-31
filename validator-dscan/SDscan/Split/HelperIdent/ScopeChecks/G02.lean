import SDscan.Split.HelperIdent.ScopeChecks.G01

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk016 : cleanCheck 16 = true := by decide +kernel
theorem clean_chunk017 : cleanCheck 17 = true := by decide +kernel
theorem clean_chunk018 : cleanCheck 18 = true := by decide +kernel
theorem clean_chunk019 : cleanCheck 19 = true := by decide +kernel
theorem clean_chunk020 : cleanCheck 20 = true := by decide +kernel
theorem clean_chunk021 : cleanCheck 21 = true := by decide +kernel
theorem clean_chunk022 : cleanCheck 22 = true := by decide +kernel
theorem clean_chunk023 : cleanCheck 23 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

