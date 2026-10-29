import SClean.ReadShape

namespace SClean.ReadShapeFacts
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — kernel-check actual retained read instructions.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_096 : ReadShape.blockCheck 96 = true := by decide +kernel
theorem chunk_097 : ReadShape.blockCheck 97 = true := by decide +kernel
theorem chunk_098 : ReadShape.blockCheck 98 = true := by decide +kernel
theorem chunk_099 : ReadShape.blockCheck 99 = true := by decide +kernel
theorem chunk_100 : ReadShape.blockCheck 100 = true := by decide +kernel
theorem chunk_101 : ReadShape.blockCheck 101 = true := by decide +kernel
theorem chunk_102 : ReadShape.blockCheck 102 = true := by decide +kernel
theorem chunk_103 : ReadShape.blockCheck 103 = true := by decide +kernel
theorem chunk_104 : ReadShape.blockCheck 104 = true := by decide +kernel
theorem chunk_105 : ReadShape.blockCheck 105 = true := by decide +kernel
theorem chunk_106 : ReadShape.blockCheck 106 = true := by decide +kernel
theorem chunk_107 : ReadShape.blockCheck 107 = true := by decide +kernel
theorem chunk_108 : ReadShape.blockCheck 108 = true := by decide +kernel
theorem chunk_109 : ReadShape.blockCheck 109 = true := by decide +kernel
theorem chunk_110 : ReadShape.blockCheck 110 = true := by decide +kernel
theorem chunk_111 : ReadShape.blockCheck 111 = true := by decide +kernel

end SClean.ReadShapeFacts
