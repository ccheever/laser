/- [observed] Local adaptation of the source-only descriptor monitor in the concurrent sc-dscan-helper worktree, 2026-10-31. Checked here independently; no other SDscan row module is imported. -/
import SDscan.Split.Line.ScalarTyping.TypeChecks.G01

/-! [observed] Finite descriptor transfer checks against the pinned scalar instructions. -/
namespace SDscan.Split.Line.ScalarTyping.Typing
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem checked_016 : chunkCheck 16 = true := by decide +kernel
theorem checked_017 : chunkCheck 17 = true := by decide +kernel
theorem checked_018 : chunkCheck 18 = true := by decide +kernel
theorem checked_019 : chunkCheck 19 = true := by decide +kernel
theorem checked_020 : chunkCheck 20 = true := by decide +kernel
theorem checked_021 : chunkCheck 21 = true := by decide +kernel
theorem checked_022 : chunkCheck 22 = true := by decide +kernel
theorem checked_023 : chunkCheck 23 = true := by decide +kernel

end SDscan.Split.Line.ScalarTyping.Typing
