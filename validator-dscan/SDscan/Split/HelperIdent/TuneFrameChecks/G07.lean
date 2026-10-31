import SDscan.Split.HelperIdent.TuneFrameChecks.G06

/-! [observed] Kernel checked reserved frame-base data. -/
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem tune_frame_056 : tuneFrameChunk 56 = true := by decide +kernel
theorem tune_frame_057 : tuneFrameChunk 57 = true := by decide +kernel
theorem tune_frame_058 : tuneFrameChunk 58 = true := by decide +kernel
theorem tune_frame_059 : tuneFrameChunk 59 = true := by decide +kernel
theorem tune_frame_060 : tuneFrameChunk 60 = true := by decide +kernel
theorem tune_frame_061 : tuneFrameChunk 61 = true := by decide +kernel
theorem tune_frame_062 : tuneFrameChunk 62 = true := by decide +kernel
theorem tune_frame_063 : tuneFrameChunk 63 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope
