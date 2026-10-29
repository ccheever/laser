import SClean.PureForms

namespace SClean.PureFormsFacts
-- @ref LLP 0002.003#34-producers — check actual pure compiler metadata at every image position.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_080 : PureForms.blockCheck 80 = true := by decide +kernel
theorem chunk_081 : PureForms.blockCheck 81 = true := by decide +kernel
theorem chunk_082 : PureForms.blockCheck 82 = true := by decide +kernel
theorem chunk_083 : PureForms.blockCheck 83 = true := by decide +kernel
theorem chunk_084 : PureForms.blockCheck 84 = true := by decide +kernel
theorem chunk_085 : PureForms.blockCheck 85 = true := by decide +kernel
theorem chunk_086 : PureForms.blockCheck 86 = true := by decide +kernel
theorem chunk_087 : PureForms.blockCheck 87 = true := by decide +kernel
theorem chunk_088 : PureForms.blockCheck 88 = true := by decide +kernel
theorem chunk_089 : PureForms.blockCheck 89 = true := by decide +kernel
theorem chunk_090 : PureForms.blockCheck 90 = true := by decide +kernel
theorem chunk_091 : PureForms.blockCheck 91 = true := by decide +kernel
theorem chunk_092 : PureForms.blockCheck 92 = true := by decide +kernel
theorem chunk_093 : PureForms.blockCheck 93 = true := by decide +kernel
theorem chunk_094 : PureForms.blockCheck 94 = true := by decide +kernel
theorem chunk_095 : PureForms.blockCheck 95 = true := by decide +kernel

end SClean.PureFormsFacts
