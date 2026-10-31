import SDscan.Split.HelperIdent.TuneFrameChecks.G08

/-! [observed] Kernel checked reserved frame-base data. -/
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem tune_frame_072 : tuneFrameChunk 72 = true := by decide +kernel
theorem tune_frame_073 : tuneFrameChunk 73 = true := by decide +kernel
theorem tune_frame_074 : tuneFrameChunk 74 = true := by decide +kernel
theorem tune_frame_075 : tuneFrameChunk 75 = true := by decide +kernel
theorem tune_frame_076 : tuneFrameChunk 76 = true := by decide +kernel
theorem tune_frame_077 : tuneFrameChunk 77 = true := by decide +kernel
theorem tune_frame_078 : tuneFrameChunk 78 = true := by decide +kernel
theorem tune_frame_079 : tuneFrameChunk 79 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope
