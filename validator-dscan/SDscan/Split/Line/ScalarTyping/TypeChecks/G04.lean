/- [observed] Local adaptation of the source-only descriptor monitor in the concurrent sc-dscan-helper worktree, 2026-10-31. Checked here independently; no other SDscan row module is imported. -/
import SDscan.Split.Line.ScalarTyping.TypeChecks.G03

/-! [observed] Finite descriptor transfer checks against the pinned scalar instructions. -/
namespace SDscan.Split.Line.ScalarTyping.Typing
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked_032 : chunkCheck 32 = true := by decide +kernel
theorem checked_033 : chunkCheck 33 = true := by decide +kernel
theorem checked_034 : chunkCheck 34 = true := by decide +kernel
theorem checked_035 : chunkCheck 35 = true := by decide +kernel
theorem checked_036 : chunkCheck 36 = true := by decide +kernel
theorem checked_037 : chunkCheck 37 = true := by decide +kernel
theorem checked_038 : chunkCheck 38 = true := by decide +kernel
theorem checked_039 : chunkCheck 39 = true := by decide +kernel

end SDscan.Split.Line.ScalarTyping.Typing
