import SDscan.Split.Line.Prior.ReturnChecks.G03

-- @ref LLP 0002.003#34-producers — kernel-check one region of return-origin propagation.
namespace SDscan.Split.Line.Prior.Returns
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem return_chunk_28 : chunk 28 = true := by decide +kernel
theorem return_chunk_29 : chunk 29 = true := by decide +kernel
theorem return_chunk_30 : chunk 30 = true := by decide +kernel
theorem return_chunk_31 : chunk 31 = true := by decide +kernel
theorem return_chunk_32 : chunk 32 = true := by decide +kernel
theorem return_chunk_33 : chunk 33 = true := by decide +kernel
theorem return_chunk_34 : chunk 34 = true := by decide +kernel
end SDscan.Split.Line.Prior.Returns
