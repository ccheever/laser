import SDscan.Split.HelperIdent.TuneFrameChecks.G00

/-! [observed] Kernel checked reserved frame-base data. -/
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem tune_frame_008 : tuneFrameChunk 8 = true := by decide +kernel
theorem tune_frame_009 : tuneFrameChunk 9 = true := by decide +kernel
theorem tune_frame_010 : tuneFrameChunk 10 = true := by decide +kernel
theorem tune_frame_011 : tuneFrameChunk 11 = true := by decide +kernel
theorem tune_frame_012 : tuneFrameChunk 12 = true := by decide +kernel
theorem tune_frame_013 : tuneFrameChunk 13 = true := by decide +kernel
theorem tune_frame_014 : tuneFrameChunk 14 = true := by decide +kernel
theorem tune_frame_015 : tuneFrameChunk 15 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope
