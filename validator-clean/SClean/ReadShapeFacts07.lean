import SClean.ReadShape

namespace SClean.ReadShapeFacts
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — kernel-check actual retained read instructions.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_112 : ReadShape.blockCheck 112 = true := by decide +kernel
theorem chunk_113 : ReadShape.blockCheck 113 = true := by decide +kernel
theorem chunk_114 : ReadShape.blockCheck 114 = true := by decide +kernel
theorem chunk_115 : ReadShape.blockCheck 115 = true := by decide +kernel
theorem chunk_116 : ReadShape.blockCheck 116 = true := by decide +kernel
theorem chunk_117 : ReadShape.blockCheck 117 = true := by decide +kernel
theorem chunk_118 : ReadShape.blockCheck 118 = true := by decide +kernel
theorem chunk_119 : ReadShape.blockCheck 119 = true := by decide +kernel
theorem chunk_120 : ReadShape.blockCheck 120 = true := by decide +kernel
theorem chunk_121 : ReadShape.blockCheck 121 = true := by decide +kernel
theorem chunk_122 : ReadShape.blockCheck 122 = true := by decide +kernel
theorem chunk_123 : ReadShape.blockCheck 123 = true := by decide +kernel
theorem chunk_124 : ReadShape.blockCheck 124 = true := by decide +kernel
theorem chunk_125 : ReadShape.blockCheck 125 = true := by decide +kernel
theorem chunk_126 : ReadShape.blockCheck 126 = true := by decide +kernel
theorem chunk_127 : ReadShape.blockCheck 127 = true := by decide +kernel

end SClean.ReadShapeFacts
