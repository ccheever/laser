import SDscan.Split.Line.Prior.ReturnChecks.G04

-- @ref LLP 0002.003#34-producers — kernel-check one region of return-origin propagation.
namespace SDscan.Split.Line.Prior.Returns
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem return_chunk_35 : chunk 35 = true := by decide +kernel
theorem return_chunk_36 : chunk 36 = true := by decide +kernel
theorem return_chunk_37 : chunk 37 = true := by decide +kernel
theorem return_chunk_38 : chunk 38 = true := by decide +kernel
theorem return_chunk_39 : chunk 39 = true := by decide +kernel
theorem return_chunk_40 : chunk 40 = true := by decide +kernel
theorem return_chunk_41 : chunk 41 = true := by decide +kernel
end SDscan.Split.Line.Prior.Returns
