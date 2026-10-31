import SDscan.Split.Line.Prior.ReturnData

-- @ref LLP 0002.003#34-producers — kernel-check one region of return-origin propagation.
namespace SDscan.Split.Line.Prior.Returns
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem return_chunk_0 : chunk 0 = true := by decide +kernel
theorem return_chunk_1 : chunk 1 = true := by decide +kernel
theorem return_chunk_2 : chunk 2 = true := by decide +kernel
theorem return_chunk_3 : chunk 3 = true := by decide +kernel
theorem return_chunk_4 : chunk 4 = true := by decide +kernel
theorem return_chunk_5 : chunk 5 = true := by decide +kernel
theorem return_chunk_6 : chunk 6 = true := by decide +kernel
end SDscan.Split.Line.Prior.Returns
