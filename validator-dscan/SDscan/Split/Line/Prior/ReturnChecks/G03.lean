import SDscan.Split.Line.Prior.ReturnChecks.G02

-- @ref LLP 0002.003#34-producers — kernel-check one region of return-origin propagation.
namespace SDscan.Split.Line.Prior.Returns
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem return_chunk_21 : chunk 21 = true := by decide +kernel
theorem return_chunk_22 : chunk 22 = true := by decide +kernel
theorem return_chunk_23 : chunk 23 = true := by decide +kernel
theorem return_chunk_24 : chunk 24 = true := by decide +kernel
theorem return_chunk_25 : chunk 25 = true := by decide +kernel
theorem return_chunk_26 : chunk 26 = true := by decide +kernel
theorem return_chunk_27 : chunk 27 = true := by decide +kernel
end SDscan.Split.Line.Prior.Returns
