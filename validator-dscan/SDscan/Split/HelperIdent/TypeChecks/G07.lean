import SDscan.Split.HelperIdent.TypeChecks.G06

/-! [observed] Finite descriptor transfer checks against the pinned scalar instructions. -/
namespace SDscan.Split.HelperIdent.Typing
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked_056 : chunkCheck 56 = true := by decide +kernel
theorem checked_057 : chunkCheck 57 = true := by decide +kernel
theorem checked_058 : chunkCheck 58 = true := by decide +kernel
theorem checked_059 : chunkCheck 59 = true := by decide +kernel
theorem checked_060 : chunkCheck 60 = true := by decide +kernel
theorem checked_061 : chunkCheck 61 = true := by decide +kernel
theorem checked_062 : chunkCheck 62 = true := by decide +kernel
theorem checked_063 : chunkCheck 63 = true := by decide +kernel

end SDscan.Split.HelperIdent.Typing
