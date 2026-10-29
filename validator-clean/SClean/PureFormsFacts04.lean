import SClean.PureForms

namespace SClean.PureFormsFacts
-- @ref LLP 0002.003#34-producers — check actual pure compiler metadata at every image position.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_064 : PureForms.blockCheck 64 = true := by decide +kernel
theorem chunk_065 : PureForms.blockCheck 65 = true := by decide +kernel
theorem chunk_066 : PureForms.blockCheck 66 = true := by decide +kernel
theorem chunk_067 : PureForms.blockCheck 67 = true := by decide +kernel
theorem chunk_068 : PureForms.blockCheck 68 = true := by decide +kernel
theorem chunk_069 : PureForms.blockCheck 69 = true := by decide +kernel
theorem chunk_070 : PureForms.blockCheck 70 = true := by decide +kernel
theorem chunk_071 : PureForms.blockCheck 71 = true := by decide +kernel
theorem chunk_072 : PureForms.blockCheck 72 = true := by decide +kernel
theorem chunk_073 : PureForms.blockCheck 73 = true := by decide +kernel
theorem chunk_074 : PureForms.blockCheck 74 = true := by decide +kernel
theorem chunk_075 : PureForms.blockCheck 75 = true := by decide +kernel
theorem chunk_076 : PureForms.blockCheck 76 = true := by decide +kernel
theorem chunk_077 : PureForms.blockCheck 77 = true := by decide +kernel
theorem chunk_078 : PureForms.blockCheck 78 = true := by decide +kernel
theorem chunk_079 : PureForms.blockCheck 79 = true := by decide +kernel

end SClean.PureFormsFacts
