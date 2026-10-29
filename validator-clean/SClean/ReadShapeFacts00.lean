import SClean.ReadShape

namespace SClean.ReadShapeFacts
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — kernel-check actual retained read instructions.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_000 : ReadShape.blockCheck 0 = true := by decide +kernel
theorem chunk_001 : ReadShape.blockCheck 1 = true := by decide +kernel
theorem chunk_002 : ReadShape.blockCheck 2 = true := by decide +kernel
theorem chunk_003 : ReadShape.blockCheck 3 = true := by decide +kernel
theorem chunk_004 : ReadShape.blockCheck 4 = true := by decide +kernel
theorem chunk_005 : ReadShape.blockCheck 5 = true := by decide +kernel
theorem chunk_006 : ReadShape.blockCheck 6 = true := by decide +kernel
theorem chunk_007 : ReadShape.blockCheck 7 = true := by decide +kernel
theorem chunk_008 : ReadShape.blockCheck 8 = true := by decide +kernel
theorem chunk_009 : ReadShape.blockCheck 9 = true := by decide +kernel
theorem chunk_010 : ReadShape.blockCheck 10 = true := by decide +kernel
theorem chunk_011 : ReadShape.blockCheck 11 = true := by decide +kernel
theorem chunk_012 : ReadShape.blockCheck 12 = true := by decide +kernel
theorem chunk_013 : ReadShape.blockCheck 13 = true := by decide +kernel
theorem chunk_014 : ReadShape.blockCheck 14 = true := by decide +kernel
theorem chunk_015 : ReadShape.blockCheck 15 = true := by decide +kernel

end SClean.ReadShapeFacts
