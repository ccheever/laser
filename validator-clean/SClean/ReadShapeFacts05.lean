import SClean.ReadShape

namespace SClean.ReadShapeFacts
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — kernel-check actual retained read instructions.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_080 : ReadShape.blockCheck 80 = true := by decide +kernel
theorem chunk_081 : ReadShape.blockCheck 81 = true := by decide +kernel
theorem chunk_082 : ReadShape.blockCheck 82 = true := by decide +kernel
theorem chunk_083 : ReadShape.blockCheck 83 = true := by decide +kernel
theorem chunk_084 : ReadShape.blockCheck 84 = true := by decide +kernel
theorem chunk_085 : ReadShape.blockCheck 85 = true := by decide +kernel
theorem chunk_086 : ReadShape.blockCheck 86 = true := by decide +kernel
theorem chunk_087 : ReadShape.blockCheck 87 = true := by decide +kernel
theorem chunk_088 : ReadShape.blockCheck 88 = true := by decide +kernel
theorem chunk_089 : ReadShape.blockCheck 89 = true := by decide +kernel
theorem chunk_090 : ReadShape.blockCheck 90 = true := by decide +kernel
theorem chunk_091 : ReadShape.blockCheck 91 = true := by decide +kernel
theorem chunk_092 : ReadShape.blockCheck 92 = true := by decide +kernel
theorem chunk_093 : ReadShape.blockCheck 93 = true := by decide +kernel
theorem chunk_094 : ReadShape.blockCheck 94 = true := by decide +kernel
theorem chunk_095 : ReadShape.blockCheck 95 = true := by decide +kernel

end SClean.ReadShapeFacts
