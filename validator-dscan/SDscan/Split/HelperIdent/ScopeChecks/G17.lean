import SDscan.Split.HelperIdent.ScopeChecks.G16

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk136 : cleanCheck 136 = true := by decide +kernel
theorem clean_chunk137 : cleanCheck 137 = true := by decide +kernel
theorem clean_chunk138 : cleanCheck 138 = true := by decide +kernel
theorem clean_chunk139 : cleanCheck 139 = true := by decide +kernel
theorem clean_chunk140 : cleanCheck 140 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

