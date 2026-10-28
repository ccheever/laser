import SClean.PureForms

namespace SClean.PureFormsFacts
-- @ref LLP 0002.003#34-producers — check actual pure compiler metadata at every image position.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_128 : PureForms.blockCheck 128 = true := by decide +kernel
theorem chunk_129 : PureForms.blockCheck 129 = true := by decide +kernel
theorem chunk_130 : PureForms.blockCheck 130 = true := by decide +kernel
theorem chunk_131 : PureForms.blockCheck 131 = true := by decide +kernel
theorem chunk_132 : PureForms.blockCheck 132 = true := by decide +kernel
theorem chunk_133 : PureForms.blockCheck 133 = true := by decide +kernel
theorem chunk_134 : PureForms.blockCheck 134 = true := by decide +kernel
theorem chunk_135 : PureForms.blockCheck 135 = true := by decide +kernel
theorem chunk_136 : PureForms.blockCheck 136 = true := by decide +kernel
theorem chunk_137 : PureForms.blockCheck 137 = true := by decide +kernel
theorem chunk_138 : PureForms.blockCheck 138 = true := by decide +kernel
theorem chunk_139 : PureForms.blockCheck 139 = true := by decide +kernel
theorem chunk_140 : PureForms.blockCheck 140 = true := by decide +kernel

end SClean.PureFormsFacts
