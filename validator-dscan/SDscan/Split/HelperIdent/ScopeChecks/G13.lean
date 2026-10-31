import SDscan.Split.HelperIdent.ScopeChecks.G12

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk104 : cleanCheck 104 = true := by decide +kernel
theorem clean_chunk105 : cleanCheck 105 = true := by decide +kernel
theorem clean_chunk106 : cleanCheck 106 = true := by decide +kernel
theorem clean_chunk107 : cleanCheck 107 = true := by decide +kernel
theorem clean_chunk108 : cleanCheck 108 = true := by decide +kernel
theorem clean_chunk109 : cleanCheck 109 = true := by decide +kernel
theorem clean_chunk110 : cleanCheck 110 = true := by decide +kernel
theorem clean_chunk111 : cleanCheck 111 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

