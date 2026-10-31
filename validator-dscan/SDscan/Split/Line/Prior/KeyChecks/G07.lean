import SDscan.Split.Line.Prior.KeyChecks.G06

-- @ref LLP 0002.003#34-producers — kernel-check a bounded region of the operand certificate.
namespace SDscan.Split.Line.Prior
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem key_chunk_49 : keyChunk 49 = true := by decide +kernel
theorem key_chunk_50 : keyChunk 50 = true := by decide +kernel
theorem key_chunk_51 : keyChunk 51 = true := by decide +kernel
theorem key_chunk_52 : keyChunk 52 = true := by decide +kernel
theorem key_chunk_53 : keyChunk 53 = true := by decide +kernel
theorem key_chunk_54 : keyChunk 54 = true := by decide +kernel
theorem key_chunk_55 : keyChunk 55 = true := by decide +kernel
end SDscan.Split.Line.Prior
