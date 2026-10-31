import SDscan.Split.Line.Prior.ReturnChecks.G00

-- @ref LLP 0002.003#34-producers — kernel-check one region of return-origin propagation.
namespace SDscan.Split.Line.Prior.Returns
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem return_chunk_7 : chunk 7 = true := by decide +kernel
theorem return_chunk_8 : chunk 8 = true := by decide +kernel
theorem return_chunk_9 : chunk 9 = true := by decide +kernel
theorem return_chunk_10 : chunk 10 = true := by decide +kernel
theorem return_chunk_11 : chunk 11 = true := by decide +kernel
theorem return_chunk_12 : chunk 12 = true := by decide +kernel
theorem return_chunk_13 : chunk 13 = true := by decide +kernel
end SDscan.Split.Line.Prior.Returns
