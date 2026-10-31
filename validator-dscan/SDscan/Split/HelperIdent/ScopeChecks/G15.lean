import SDscan.Split.HelperIdent.ScopeChecks.G14

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk120 : cleanCheck 120 = true := by decide +kernel
theorem clean_chunk121 : cleanCheck 121 = true := by decide +kernel
theorem clean_chunk122 : cleanCheck 122 = true := by decide +kernel
theorem clean_chunk123 : cleanCheck 123 = true := by decide +kernel
theorem clean_chunk124 : cleanCheck 124 = true := by decide +kernel
theorem clean_chunk125 : cleanCheck 125 = true := by decide +kernel
theorem clean_chunk126 : cleanCheck 126 = true := by decide +kernel
theorem clean_chunk127 : cleanCheck 127 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

