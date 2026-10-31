import SDscan.Split.Line.Prior.ReturnChecks.G06

-- @ref LLP 0002.003#34-producers — kernel-check one region of return-origin propagation.
namespace SDscan.Split.Line.Prior.Returns
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem return_chunk_49 : chunk 49 = true := by decide +kernel
theorem return_chunk_50 : chunk 50 = true := by decide +kernel
theorem return_chunk_51 : chunk 51 = true := by decide +kernel
theorem return_chunk_52 : chunk 52 = true := by decide +kernel
theorem return_chunk_53 : chunk 53 = true := by decide +kernel
theorem return_chunk_54 : chunk 54 = true := by decide +kernel
theorem return_chunk_55 : chunk 55 = true := by decide +kernel
end SDscan.Split.Line.Prior.Returns
