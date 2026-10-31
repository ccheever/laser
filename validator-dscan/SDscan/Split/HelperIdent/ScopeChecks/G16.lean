import SDscan.Split.HelperIdent.ScopeChecks.G15

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk128 : cleanCheck 128 = true := by decide +kernel
theorem clean_chunk129 : cleanCheck 129 = true := by decide +kernel
theorem clean_chunk130 : cleanCheck 130 = true := by decide +kernel
theorem clean_chunk131 : cleanCheck 131 = true := by decide +kernel
theorem clean_chunk132 : cleanCheck 132 = true := by decide +kernel
theorem clean_chunk133 : cleanCheck 133 = true := by decide +kernel
theorem clean_chunk134 : cleanCheck 134 = true := by decide +kernel
theorem clean_chunk135 : cleanCheck 135 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

