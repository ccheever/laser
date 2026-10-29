import SClean.ReadShape

namespace SClean.ReadShapeFacts
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — kernel-check actual retained read instructions.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_032 : ReadShape.blockCheck 32 = true := by decide +kernel
theorem chunk_033 : ReadShape.blockCheck 33 = true := by decide +kernel
theorem chunk_034 : ReadShape.blockCheck 34 = true := by decide +kernel
theorem chunk_035 : ReadShape.blockCheck 35 = true := by decide +kernel
theorem chunk_036 : ReadShape.blockCheck 36 = true := by decide +kernel
theorem chunk_037 : ReadShape.blockCheck 37 = true := by decide +kernel
theorem chunk_038 : ReadShape.blockCheck 38 = true := by decide +kernel
theorem chunk_039 : ReadShape.blockCheck 39 = true := by decide +kernel
theorem chunk_040 : ReadShape.blockCheck 40 = true := by decide +kernel
theorem chunk_041 : ReadShape.blockCheck 41 = true := by decide +kernel
theorem chunk_042 : ReadShape.blockCheck 42 = true := by decide +kernel
theorem chunk_043 : ReadShape.blockCheck 43 = true := by decide +kernel
theorem chunk_044 : ReadShape.blockCheck 44 = true := by decide +kernel
theorem chunk_045 : ReadShape.blockCheck 45 = true := by decide +kernel
theorem chunk_046 : ReadShape.blockCheck 46 = true := by decide +kernel
theorem chunk_047 : ReadShape.blockCheck 47 = true := by decide +kernel

end SClean.ReadShapeFacts
