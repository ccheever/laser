import SClean.PureForms

namespace SClean.PureFormsFacts
-- @ref LLP 0002.003#34-producers — check actual pure compiler metadata at every image position.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_112 : PureForms.blockCheck 112 = true := by decide +kernel
theorem chunk_113 : PureForms.blockCheck 113 = true := by decide +kernel
theorem chunk_114 : PureForms.blockCheck 114 = true := by decide +kernel
theorem chunk_115 : PureForms.blockCheck 115 = true := by decide +kernel
theorem chunk_116 : PureForms.blockCheck 116 = true := by decide +kernel
theorem chunk_117 : PureForms.blockCheck 117 = true := by decide +kernel
theorem chunk_118 : PureForms.blockCheck 118 = true := by decide +kernel
theorem chunk_119 : PureForms.blockCheck 119 = true := by decide +kernel
theorem chunk_120 : PureForms.blockCheck 120 = true := by decide +kernel
theorem chunk_121 : PureForms.blockCheck 121 = true := by decide +kernel
theorem chunk_122 : PureForms.blockCheck 122 = true := by decide +kernel
theorem chunk_123 : PureForms.blockCheck 123 = true := by decide +kernel
theorem chunk_124 : PureForms.blockCheck 124 = true := by decide +kernel
theorem chunk_125 : PureForms.blockCheck 125 = true := by decide +kernel
theorem chunk_126 : PureForms.blockCheck 126 = true := by decide +kernel
theorem chunk_127 : PureForms.blockCheck 127 = true := by decide +kernel

end SClean.PureFormsFacts
