/- [observed] Local adaptation of the source-only descriptor monitor in the concurrent sc-dscan-helper worktree, 2026-10-31. Checked here independently; no other SDscan row module is imported. -/
import SDscan.Split.Line.ScalarTyping.TypeChecks.G04

/-! [observed] Finite descriptor transfer checks against the pinned scalar instructions. -/
namespace SDscan.Split.Line.ScalarTyping.Typing
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked_040 : chunkCheck 40 = true := by decide +kernel
theorem checked_041 : chunkCheck 41 = true := by decide +kernel
theorem checked_042 : chunkCheck 42 = true := by decide +kernel
theorem checked_043 : chunkCheck 43 = true := by decide +kernel
theorem checked_044 : chunkCheck 44 = true := by decide +kernel
theorem checked_045 : chunkCheck 45 = true := by decide +kernel
theorem checked_046 : chunkCheck 46 = true := by decide +kernel
theorem checked_047 : chunkCheck 47 = true := by decide +kernel

end SDscan.Split.Line.ScalarTyping.Typing
