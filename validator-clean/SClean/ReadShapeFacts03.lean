import SClean.ReadShape

namespace SClean.ReadShapeFacts
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — kernel-check actual retained read instructions.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_048 : ReadShape.blockCheck 48 = true := by decide +kernel
theorem chunk_049 : ReadShape.blockCheck 49 = true := by decide +kernel
theorem chunk_050 : ReadShape.blockCheck 50 = true := by decide +kernel
theorem chunk_051 : ReadShape.blockCheck 51 = true := by decide +kernel
theorem chunk_052 : ReadShape.blockCheck 52 = true := by decide +kernel
theorem chunk_053 : ReadShape.blockCheck 53 = true := by decide +kernel
theorem chunk_054 : ReadShape.blockCheck 54 = true := by decide +kernel
theorem chunk_055 : ReadShape.blockCheck 55 = true := by decide +kernel
theorem chunk_056 : ReadShape.blockCheck 56 = true := by decide +kernel
theorem chunk_057 : ReadShape.blockCheck 57 = true := by decide +kernel
theorem chunk_058 : ReadShape.blockCheck 58 = true := by decide +kernel
theorem chunk_059 : ReadShape.blockCheck 59 = true := by decide +kernel
theorem chunk_060 : ReadShape.blockCheck 60 = true := by decide +kernel
theorem chunk_061 : ReadShape.blockCheck 61 = true := by decide +kernel
theorem chunk_062 : ReadShape.blockCheck 62 = true := by decide +kernel
theorem chunk_063 : ReadShape.blockCheck 63 = true := by decide +kernel

end SClean.ReadShapeFacts
