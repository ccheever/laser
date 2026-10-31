/- [observed] Local adaptation of the source-only descriptor monitor in the concurrent sc-dscan-helper worktree, 2026-10-31. Checked here independently; no other SDscan row module is imported. -/
import SDscan.Split.Line.ScalarTyping.TypeChecks.G02

/-! [observed] Finite descriptor transfer checks against the pinned scalar instructions. -/
namespace SDscan.Split.Line.ScalarTyping.Typing
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked_024 : chunkCheck 24 = true := by decide +kernel
theorem checked_025 : chunkCheck 25 = true := by decide +kernel
theorem checked_026 : chunkCheck 26 = true := by decide +kernel
theorem checked_027 : chunkCheck 27 = true := by decide +kernel
theorem checked_028 : chunkCheck 28 = true := by decide +kernel
theorem checked_029 : chunkCheck 29 = true := by decide +kernel
theorem checked_030 : chunkCheck 30 = true := by decide +kernel
theorem checked_031 : chunkCheck 31 = true := by decide +kernel

end SDscan.Split.Line.ScalarTyping.Typing
