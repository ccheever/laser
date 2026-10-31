import SDscan.Split.HelperIdent.ScopeChecks.G10

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk088 : cleanCheck 88 = true := by decide +kernel
theorem clean_chunk089 : cleanCheck 89 = true := by decide +kernel
theorem clean_chunk090 : cleanCheck 90 = true := by decide +kernel
theorem clean_chunk091 : cleanCheck 91 = true := by decide +kernel
theorem clean_chunk092 : cleanCheck 92 = true := by decide +kernel
theorem clean_chunk093 : cleanCheck 93 = true := by decide +kernel
theorem clean_chunk094 : cleanCheck 94 = true := by decide +kernel
theorem clean_chunk095 : cleanCheck 95 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

