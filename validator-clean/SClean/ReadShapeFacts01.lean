import SClean.ReadShape

namespace SClean.ReadShapeFacts
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — kernel-check actual retained read instructions.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_016 : ReadShape.blockCheck 16 = true := by decide +kernel
theorem chunk_017 : ReadShape.blockCheck 17 = true := by decide +kernel
theorem chunk_018 : ReadShape.blockCheck 18 = true := by decide +kernel
theorem chunk_019 : ReadShape.blockCheck 19 = true := by decide +kernel
theorem chunk_020 : ReadShape.blockCheck 20 = true := by decide +kernel
theorem chunk_021 : ReadShape.blockCheck 21 = true := by decide +kernel
theorem chunk_022 : ReadShape.blockCheck 22 = true := by decide +kernel
theorem chunk_023 : ReadShape.blockCheck 23 = true := by decide +kernel
theorem chunk_024 : ReadShape.blockCheck 24 = true := by decide +kernel
theorem chunk_025 : ReadShape.blockCheck 25 = true := by decide +kernel
theorem chunk_026 : ReadShape.blockCheck 26 = true := by decide +kernel
theorem chunk_027 : ReadShape.blockCheck 27 = true := by decide +kernel
theorem chunk_028 : ReadShape.blockCheck 28 = true := by decide +kernel
theorem chunk_029 : ReadShape.blockCheck 29 = true := by decide +kernel
theorem chunk_030 : ReadShape.blockCheck 30 = true := by decide +kernel
theorem chunk_031 : ReadShape.blockCheck 31 = true := by decide +kernel

end SClean.ReadShapeFacts
