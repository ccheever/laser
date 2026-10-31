import SDscan.Split.HelperIdent.TuneFrameChecks.G09

/-! [observed] Kernel checked reserved frame-base data. -/
namespace SDscan.Split.HelperIdent.FrameScope
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem tune_frame_080 : tuneFrameChunk 80 = true := by decide +kernel
theorem tune_frame_081 : tuneFrameChunk 81 = true := by decide +kernel
theorem tune_frame_082 : tuneFrameChunk 82 = true := by decide +kernel
theorem tune_frame_083 : tuneFrameChunk 83 = true := by decide +kernel
theorem tune_frame_084 : tuneFrameChunk 84 = true := by decide +kernel
theorem tune_frame_085 : tuneFrameChunk 85 = true := by decide +kernel
theorem tune_frame_086 : tuneFrameChunk 86 = true := by decide +kernel
theorem tune_frame_087 : tuneFrameChunk 87 = true := by decide +kernel

end SDscan.Split.HelperIdent.FrameScope
