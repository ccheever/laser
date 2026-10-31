import SDscan.Split.Line.Prior.ReturnChecks.G07

-- @ref LLP 0002.003#34-producers — kernel-check one region of return-origin propagation.
namespace SDscan.Split.Line.Prior.Returns
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem return_chunk_56 : chunk 56 = true := by decide +kernel
theorem return_chunk_57 : chunk 57 = true := by decide +kernel
theorem return_chunk_58 : chunk 58 = true := by decide +kernel
theorem return_chunk_59 : chunk 59 = true := by decide +kernel
theorem return_chunk_60 : chunk 60 = true := by decide +kernel
theorem return_chunk_61 : chunk 61 = true := by decide +kernel
theorem return_chunk_62 : chunk 62 = true := by decide +kernel
end SDscan.Split.Line.Prior.Returns
