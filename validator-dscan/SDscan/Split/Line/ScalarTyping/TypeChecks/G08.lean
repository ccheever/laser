/- [observed] Local adaptation of the source-only descriptor monitor in the concurrent sc-dscan-helper worktree, 2026-10-31. Checked here independently; no other SDscan row module is imported. -/
import SDscan.Split.Line.ScalarTyping.TypeChecks.G07

/-! [observed] Finite descriptor transfer checks against the pinned scalar instructions. -/
namespace SDscan.Split.Line.ScalarTyping.Typing
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked_064 : chunkCheck 64 = true := by decide +kernel
theorem checked_065 : chunkCheck 65 = true := by decide +kernel
theorem checked_066 : chunkCheck 66 = true := by decide +kernel
theorem checked_067 : chunkCheck 67 = true := by decide +kernel
theorem checked_068 : chunkCheck 68 = true := by decide +kernel

end SDscan.Split.Line.ScalarTyping.Typing
