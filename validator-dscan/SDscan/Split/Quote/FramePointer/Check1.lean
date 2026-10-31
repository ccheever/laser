import SDscan.Split.Quote.FramePointer.Check0

-- @ref LLP 0002.003#34-producers — kernel-check the remaining pointer-origin table.
namespace SDscan.Split.Quote.FramePointer
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem checked_last : ∀ chunk : Fin 34, checkChunk (35+chunk.val) = true := by decide +kernel
end SDscan.Split.Quote.FramePointer
