import SDscan.Split.HelperIdent.TuneFrameCheck

/-! [observed] Kernel checked reserved frame-base data. -/
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem tune_frame_000 : tuneFrameChunk 0 = true := by decide +kernel
theorem tune_frame_001 : tuneFrameChunk 1 = true := by decide +kernel
theorem tune_frame_002 : tuneFrameChunk 2 = true := by decide +kernel
theorem tune_frame_003 : tuneFrameChunk 3 = true := by decide +kernel
theorem tune_frame_004 : tuneFrameChunk 4 = true := by decide +kernel
theorem tune_frame_005 : tuneFrameChunk 5 = true := by decide +kernel
theorem tune_frame_006 : tuneFrameChunk 6 = true := by decide +kernel
theorem tune_frame_007 : tuneFrameChunk 7 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope
