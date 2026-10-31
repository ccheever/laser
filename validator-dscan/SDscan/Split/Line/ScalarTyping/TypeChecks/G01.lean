/- [observed] Local adaptation of the source-only descriptor monitor in the concurrent sc-dscan-helper worktree, 2026-10-31. Checked here independently; no other SDscan row module is imported. -/
import SDscan.Split.Line.ScalarTyping.TypeChecks.G00

/-! [observed] Finite descriptor transfer checks against the pinned scalar instructions. -/
namespace SDscan.Split.Line.ScalarTyping.Typing
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked_008 : chunkCheck 8 = true := by decide +kernel
theorem checked_009 : chunkCheck 9 = true := by decide +kernel
theorem checked_010 : chunkCheck 10 = true := by decide +kernel
theorem checked_011 : chunkCheck 11 = true := by decide +kernel
theorem checked_012 : chunkCheck 12 = true := by decide +kernel
theorem checked_013 : chunkCheck 13 = true := by decide +kernel
theorem checked_014 : chunkCheck 14 = true := by decide +kernel
theorem checked_015 : chunkCheck 15 = true := by decide +kernel

end SDscan.Split.Line.ScalarTyping.Typing
