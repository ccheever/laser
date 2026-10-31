/- [observed] Local adaptation of the source-only descriptor monitor in the concurrent sc-dscan-helper worktree, 2026-10-31. Checked here independently; no other SDscan row module is imported. -/
import SDscan.Split.Line.ScalarTyping.TypeChecks.G05

/-! [observed] Finite descriptor transfer checks against the pinned scalar instructions. -/
namespace SDscan.Split.Line.ScalarTyping.Typing
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked_048 : chunkCheck 48 = true := by decide +kernel
theorem checked_049 : chunkCheck 49 = true := by decide +kernel
theorem checked_050 : chunkCheck 50 = true := by decide +kernel
theorem checked_051 : chunkCheck 51 = true := by decide +kernel
theorem checked_052 : chunkCheck 52 = true := by decide +kernel
theorem checked_053 : chunkCheck 53 = true := by decide +kernel
theorem checked_054 : chunkCheck 54 = true := by decide +kernel
theorem checked_055 : chunkCheck 55 = true := by decide +kernel

end SDscan.Split.Line.ScalarTyping.Typing
