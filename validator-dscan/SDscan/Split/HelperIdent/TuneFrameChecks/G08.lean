import SDscan.Split.HelperIdent.TuneFrameChecks.G07

/-! [observed] Kernel checked reserved frame-base data. -/
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem tune_frame_064 : tuneFrameChunk 64 = true := by decide +kernel
theorem tune_frame_065 : tuneFrameChunk 65 = true := by decide +kernel
theorem tune_frame_066 : tuneFrameChunk 66 = true := by decide +kernel
theorem tune_frame_067 : tuneFrameChunk 67 = true := by decide +kernel
theorem tune_frame_068 : tuneFrameChunk 68 = true := by decide +kernel
theorem tune_frame_069 : tuneFrameChunk 69 = true := by decide +kernel
theorem tune_frame_070 : tuneFrameChunk 70 = true := by decide +kernel
theorem tune_frame_071 : tuneFrameChunk 71 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope
