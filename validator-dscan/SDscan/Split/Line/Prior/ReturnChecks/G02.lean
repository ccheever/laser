import SDscan.Split.Line.Prior.ReturnChecks.G01

-- @ref LLP 0002.003#34-producers — kernel-check one region of return-origin propagation.
namespace SDscan.Split.Line.Prior.Returns
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem return_chunk_14 : chunk 14 = true := by decide +kernel
theorem return_chunk_15 : chunk 15 = true := by decide +kernel
theorem return_chunk_16 : chunk 16 = true := by decide +kernel
theorem return_chunk_17 : chunk 17 = true := by decide +kernel
theorem return_chunk_18 : chunk 18 = true := by decide +kernel
theorem return_chunk_19 : chunk 19 = true := by decide +kernel
theorem return_chunk_20 : chunk 20 = true := by decide +kernel
end SDscan.Split.Line.Prior.Returns
