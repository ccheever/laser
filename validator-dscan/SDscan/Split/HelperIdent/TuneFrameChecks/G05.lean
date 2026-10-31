import SDscan.Split.HelperIdent.TuneFrameChecks.G04

/-! [observed] Kernel checked reserved frame-base data. -/
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem tune_frame_040 : tuneFrameChunk 40 = true := by decide +kernel
theorem tune_frame_041 : tuneFrameChunk 41 = true := by decide +kernel
theorem tune_frame_042 : tuneFrameChunk 42 = true := by decide +kernel
theorem tune_frame_043 : tuneFrameChunk 43 = true := by decide +kernel
theorem tune_frame_044 : tuneFrameChunk 44 = true := by decide +kernel
theorem tune_frame_045 : tuneFrameChunk 45 = true := by decide +kernel
theorem tune_frame_046 : tuneFrameChunk 46 = true := by decide +kernel
theorem tune_frame_047 : tuneFrameChunk 47 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope
