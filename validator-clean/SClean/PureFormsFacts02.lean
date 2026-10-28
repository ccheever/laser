import SClean.PureForms

namespace SClean.PureFormsFacts
-- @ref LLP 0002.003#34-producers — check actual pure compiler metadata at every image position.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_032 : PureForms.blockCheck 32 = true := by decide +kernel
theorem chunk_033 : PureForms.blockCheck 33 = true := by decide +kernel
theorem chunk_034 : PureForms.blockCheck 34 = true := by decide +kernel
theorem chunk_035 : PureForms.blockCheck 35 = true := by decide +kernel
theorem chunk_036 : PureForms.blockCheck 36 = true := by decide +kernel
theorem chunk_037 : PureForms.blockCheck 37 = true := by decide +kernel
theorem chunk_038 : PureForms.blockCheck 38 = true := by decide +kernel
theorem chunk_039 : PureForms.blockCheck 39 = true := by decide +kernel
theorem chunk_040 : PureForms.blockCheck 40 = true := by decide +kernel
theorem chunk_041 : PureForms.blockCheck 41 = true := by decide +kernel
theorem chunk_042 : PureForms.blockCheck 42 = true := by decide +kernel
theorem chunk_043 : PureForms.blockCheck 43 = true := by decide +kernel
theorem chunk_044 : PureForms.blockCheck 44 = true := by decide +kernel
theorem chunk_045 : PureForms.blockCheck 45 = true := by decide +kernel
theorem chunk_046 : PureForms.blockCheck 46 = true := by decide +kernel
theorem chunk_047 : PureForms.blockCheck 47 = true := by decide +kernel

end SClean.PureFormsFacts
