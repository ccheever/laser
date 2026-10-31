import SDscan.Split.Line.Prior.ReturnChecks.G08

-- @ref LLP 0002.003#34-producers — kernel-check one region of return-origin propagation.
namespace SDscan.Split.Line.Prior.Returns
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem return_chunk_63 : chunk 63 = true := by decide +kernel
theorem return_chunk_64 : chunk 64 = true := by decide +kernel
theorem return_chunk_65 : chunk 65 = true := by decide +kernel
theorem return_chunk_66 : chunk 66 = true := by decide +kernel
theorem return_chunk_67 : chunk 67 = true := by decide +kernel
theorem return_chunk_68 : chunk 68 = true := by decide +kernel
theorem return_chunk_69 : chunk 69 = true := by decide +kernel
end SDscan.Split.Line.Prior.Returns
