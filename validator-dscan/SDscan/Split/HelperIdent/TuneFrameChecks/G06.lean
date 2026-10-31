import SDscan.Split.HelperIdent.TuneFrameChecks.G05

/-! [observed] Kernel checked reserved frame-base data. -/
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem tune_frame_048 : tuneFrameChunk 48 = true := by decide +kernel
theorem tune_frame_049 : tuneFrameChunk 49 = true := by decide +kernel
theorem tune_frame_050 : tuneFrameChunk 50 = true := by decide +kernel
theorem tune_frame_051 : tuneFrameChunk 51 = true := by decide +kernel
theorem tune_frame_052 : tuneFrameChunk 52 = true := by decide +kernel
theorem tune_frame_053 : tuneFrameChunk 53 = true := by decide +kernel
theorem tune_frame_054 : tuneFrameChunk 54 = true := by decide +kernel
theorem tune_frame_055 : tuneFrameChunk 55 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope
