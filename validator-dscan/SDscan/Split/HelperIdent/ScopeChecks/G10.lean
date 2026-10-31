import SDscan.Split.HelperIdent.ScopeChecks.G09

-- @ref LLP 0002.003#34-producers — bounded cleanup memory constructor checks.
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem clean_chunk080 : cleanCheck 80 = true := by decide +kernel
theorem clean_chunk081 : cleanCheck 81 = true := by decide +kernel
theorem clean_chunk082 : cleanCheck 82 = true := by decide +kernel
theorem clean_chunk083 : cleanCheck 83 = true := by decide +kernel
theorem clean_chunk084 : cleanCheck 84 = true := by decide +kernel
theorem clean_chunk085 : cleanCheck 85 = true := by decide +kernel
theorem clean_chunk086 : cleanCheck 86 = true := by decide +kernel
theorem clean_chunk087 : cleanCheck 87 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope

