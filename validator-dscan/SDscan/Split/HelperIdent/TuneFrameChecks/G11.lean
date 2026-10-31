import SDscan.Split.HelperIdent.TuneFrameChecks.G10

/-! [observed] Kernel checked reserved frame-base data. -/
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem tune_frame_088 : tuneFrameChunk 88 = true := by decide +kernel
theorem tune_frame_089 : tuneFrameChunk 89 = true := by decide +kernel
theorem tune_frame_090 : tuneFrameChunk 90 = true := by decide +kernel
theorem tune_frame_091 : tuneFrameChunk 91 = true := by decide +kernel
theorem tune_frame_092 : tuneFrameChunk 92 = true := by decide +kernel
theorem tune_frame_093 : tuneFrameChunk 93 = true := by decide +kernel
theorem tune_frame_094 : tuneFrameChunk 94 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope
