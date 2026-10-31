import SDscan.Split.HelperIdent.TuneFrameChecks.G01

/-! [observed] Kernel checked reserved frame-base data. -/
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem tune_frame_016 : tuneFrameChunk 16 = true := by decide +kernel
theorem tune_frame_017 : tuneFrameChunk 17 = true := by decide +kernel
theorem tune_frame_018 : tuneFrameChunk 18 = true := by decide +kernel
theorem tune_frame_019 : tuneFrameChunk 19 = true := by decide +kernel
theorem tune_frame_020 : tuneFrameChunk 20 = true := by decide +kernel
theorem tune_frame_021 : tuneFrameChunk 21 = true := by decide +kernel
theorem tune_frame_022 : tuneFrameChunk 22 = true := by decide +kernel
theorem tune_frame_023 : tuneFrameChunk 23 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope
