import SClean.ReadShape

namespace SClean.ReadShapeFacts
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — kernel-check actual retained read instructions.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_064 : ReadShape.blockCheck 64 = true := by decide +kernel
theorem chunk_065 : ReadShape.blockCheck 65 = true := by decide +kernel
theorem chunk_066 : ReadShape.blockCheck 66 = true := by decide +kernel
theorem chunk_067 : ReadShape.blockCheck 67 = true := by decide +kernel
theorem chunk_068 : ReadShape.blockCheck 68 = true := by decide +kernel
theorem chunk_069 : ReadShape.blockCheck 69 = true := by decide +kernel
theorem chunk_070 : ReadShape.blockCheck 70 = true := by decide +kernel
theorem chunk_071 : ReadShape.blockCheck 71 = true := by decide +kernel
theorem chunk_072 : ReadShape.blockCheck 72 = true := by decide +kernel
theorem chunk_073 : ReadShape.blockCheck 73 = true := by decide +kernel
theorem chunk_074 : ReadShape.blockCheck 74 = true := by decide +kernel
theorem chunk_075 : ReadShape.blockCheck 75 = true := by decide +kernel
theorem chunk_076 : ReadShape.blockCheck 76 = true := by decide +kernel
theorem chunk_077 : ReadShape.blockCheck 77 = true := by decide +kernel
theorem chunk_078 : ReadShape.blockCheck 78 = true := by decide +kernel
theorem chunk_079 : ReadShape.blockCheck 79 = true := by decide +kernel

end SClean.ReadShapeFacts
