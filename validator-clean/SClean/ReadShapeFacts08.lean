import SClean.ReadShape

namespace SClean.ReadShapeFacts
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — kernel-check actual retained read instructions.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_128 : ReadShape.blockCheck 128 = true := by decide +kernel
theorem chunk_129 : ReadShape.blockCheck 129 = true := by decide +kernel
theorem chunk_130 : ReadShape.blockCheck 130 = true := by decide +kernel
theorem chunk_131 : ReadShape.blockCheck 131 = true := by decide +kernel
theorem chunk_132 : ReadShape.blockCheck 132 = true := by decide +kernel
theorem chunk_133 : ReadShape.blockCheck 133 = true := by decide +kernel
theorem chunk_134 : ReadShape.blockCheck 134 = true := by decide +kernel
theorem chunk_135 : ReadShape.blockCheck 135 = true := by decide +kernel
theorem chunk_136 : ReadShape.blockCheck 136 = true := by decide +kernel
theorem chunk_137 : ReadShape.blockCheck 137 = true := by decide +kernel
theorem chunk_138 : ReadShape.blockCheck 138 = true := by decide +kernel
theorem chunk_139 : ReadShape.blockCheck 139 = true := by decide +kernel
theorem chunk_140 : ReadShape.blockCheck 140 = true := by decide +kernel

end SClean.ReadShapeFacts
