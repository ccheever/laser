import SDscan.Split.Quote.FramePointer.Data

-- @ref LLP 0002.003#34-producers — kernel-check one bounded half of the pointer-origin table.
namespace SDscan.Split.Quote.FramePointer
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem checked_first : ∀ chunk : Fin 35, checkChunk chunk.val = true := by decide +kernel
end SDscan.Split.Quote.FramePointer
