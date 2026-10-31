import SDscan.Split.HelperIdent.TypeCheck

/-! [observed] Finite descriptor transfer checks against the pinned scalar instructions. -/
namespace SDscan.Split.HelperIdent.Typing
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked_000 : chunkCheck 0 = true := by decide +kernel
theorem checked_001 : chunkCheck 1 = true := by decide +kernel
theorem checked_002 : chunkCheck 2 = true := by decide +kernel
theorem checked_003 : chunkCheck 3 = true := by decide +kernel
theorem checked_004 : chunkCheck 4 = true := by decide +kernel
theorem checked_005 : chunkCheck 5 = true := by decide +kernel
theorem checked_006 : chunkCheck 6 = true := by decide +kernel
theorem checked_007 : chunkCheck 7 = true := by decide +kernel

end SDscan.Split.HelperIdent.Typing
