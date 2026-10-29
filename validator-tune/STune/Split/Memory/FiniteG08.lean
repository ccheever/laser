import STune.Split.Memory.Metadata

-- @ref LLP 0002.003#34-producers — bounded kernel checks of every memory replay block.
namespace STune.Split.Memory.Metadata
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunk_128 : chunk 128 = true := by decide +kernel
theorem chunk_129 : chunk 129 = true := by decide +kernel
theorem chunk_130 : chunk 130 = true := by decide +kernel
theorem chunk_131 : chunk 131 = true := by decide +kernel
theorem chunk_132 : chunk 132 = true := by decide +kernel
theorem chunk_133 : chunk 133 = true := by decide +kernel
theorem chunk_134 : chunk 134 = true := by decide +kernel
theorem chunk_135 : chunk 135 = true := by decide +kernel
theorem chunk_136 : chunk 136 = true := by decide +kernel
theorem chunk_137 : chunk 137 = true := by decide +kernel
theorem chunk_138 : chunk 138 = true := by decide +kernel
theorem chunk_139 : chunk 139 = true := by decide +kernel
theorem chunk_140 : chunk 140 = true := by decide +kernel
theorem chunk_141 : chunk 141 = true := by decide +kernel
theorem chunk_142 : chunk 142 = true := by decide +kernel
theorem chunk_143 : chunk 143 = true := by decide +kernel
end STune.Split.Memory.Metadata
