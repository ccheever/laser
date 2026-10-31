import SDscan.Split.HelperIdent.ScopeChecks.G11

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk096 : cleanCheck 96 = true := by decide +kernel
theorem clean_chunk097 : cleanCheck 97 = true := by decide +kernel
theorem clean_chunk098 : cleanCheck 98 = true := by decide +kernel
theorem clean_chunk099 : cleanCheck 99 = true := by decide +kernel
theorem clean_chunk100 : cleanCheck 100 = true := by decide +kernel
theorem clean_chunk101 : cleanCheck 101 = true := by decide +kernel
theorem clean_chunk102 : cleanCheck 102 = true := by decide +kernel
theorem clean_chunk103 : cleanCheck 103 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

