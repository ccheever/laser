import SDscan.Split.Line.Prior.KeyChecks.G05

-- @ref LLP 0002.003#34-producers — kernel-check a bounded region of the operand certificate.
namespace SDscan.Split.Line.Prior
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem key_chunk_42 : keyChunk 42 = true := by decide +kernel
theorem key_chunk_43 : keyChunk 43 = true := by decide +kernel
theorem key_chunk_44 : keyChunk 44 = true := by decide +kernel
theorem key_chunk_45 : keyChunk 45 = true := by decide +kernel
theorem key_chunk_46 : keyChunk 46 = true := by decide +kernel
theorem key_chunk_47 : keyChunk 47 = true := by decide +kernel
theorem key_chunk_48 : keyChunk 48 = true := by decide +kernel
end SDscan.Split.Line.Prior
