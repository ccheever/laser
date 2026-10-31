import SDscan.Split.HelperIdent.TuneFrameChecks.G02

/-! [observed] Kernel checked reserved frame-base data. -/
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem tune_frame_024 : tuneFrameChunk 24 = true := by decide +kernel
theorem tune_frame_025 : tuneFrameChunk 25 = true := by decide +kernel
theorem tune_frame_026 : tuneFrameChunk 26 = true := by decide +kernel
theorem tune_frame_027 : tuneFrameChunk 27 = true := by decide +kernel
theorem tune_frame_028 : tuneFrameChunk 28 = true := by decide +kernel
theorem tune_frame_029 : tuneFrameChunk 29 = true := by decide +kernel
theorem tune_frame_030 : tuneFrameChunk 30 = true := by decide +kernel
theorem tune_frame_031 : tuneFrameChunk 31 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope
