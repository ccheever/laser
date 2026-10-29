import SClean.PureForms

namespace SClean.PureFormsFacts
-- @ref LLP 0002.003#34-producers — check actual pure compiler metadata at every image position.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_000 : PureForms.blockCheck 0 = true := by decide +kernel
theorem chunk_001 : PureForms.blockCheck 1 = true := by decide +kernel
theorem chunk_002 : PureForms.blockCheck 2 = true := by decide +kernel
theorem chunk_003 : PureForms.blockCheck 3 = true := by decide +kernel
theorem chunk_004 : PureForms.blockCheck 4 = true := by decide +kernel
theorem chunk_005 : PureForms.blockCheck 5 = true := by decide +kernel
theorem chunk_006 : PureForms.blockCheck 6 = true := by decide +kernel
theorem chunk_007 : PureForms.blockCheck 7 = true := by decide +kernel
theorem chunk_008 : PureForms.blockCheck 8 = true := by decide +kernel
theorem chunk_009 : PureForms.blockCheck 9 = true := by decide +kernel
theorem chunk_010 : PureForms.blockCheck 10 = true := by decide +kernel
theorem chunk_011 : PureForms.blockCheck 11 = true := by decide +kernel
theorem chunk_012 : PureForms.blockCheck 12 = true := by decide +kernel
theorem chunk_013 : PureForms.blockCheck 13 = true := by decide +kernel
theorem chunk_014 : PureForms.blockCheck 14 = true := by decide +kernel
theorem chunk_015 : PureForms.blockCheck 15 = true := by decide +kernel

end SClean.PureFormsFacts
