import SDscan.Split.HelperIdent.TuneFrameChecks.G03

/-! [observed] Kernel checked reserved frame-base data. -/
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem tune_frame_032 : tuneFrameChunk 32 = true := by decide +kernel
theorem tune_frame_033 : tuneFrameChunk 33 = true := by decide +kernel
theorem tune_frame_034 : tuneFrameChunk 34 = true := by decide +kernel
theorem tune_frame_035 : tuneFrameChunk 35 = true := by decide +kernel
theorem tune_frame_036 : tuneFrameChunk 36 = true := by decide +kernel
theorem tune_frame_037 : tuneFrameChunk 37 = true := by decide +kernel
theorem tune_frame_038 : tuneFrameChunk 38 = true := by decide +kernel
theorem tune_frame_039 : tuneFrameChunk 39 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope
