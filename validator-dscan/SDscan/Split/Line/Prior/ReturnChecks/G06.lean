import SDscan.Split.Line.Prior.ReturnChecks.G05

-- @ref LLP 0002.003#34-producers — kernel-check one region of return-origin propagation.
namespace SDscan.Split.Line.Prior.Returns
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem return_chunk_42 : chunk 42 = true := by decide +kernel
theorem return_chunk_43 : chunk 43 = true := by decide +kernel
theorem return_chunk_44 : chunk 44 = true := by decide +kernel
theorem return_chunk_45 : chunk 45 = true := by decide +kernel
theorem return_chunk_46 : chunk 46 = true := by decide +kernel
theorem return_chunk_47 : chunk 47 = true := by decide +kernel
theorem return_chunk_48 : chunk 48 = true := by decide +kernel
end SDscan.Split.Line.Prior.Returns
