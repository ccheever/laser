import SClean.PureForms

namespace SClean.PureFormsFacts
-- @ref LLP 0002.003#34-producers — check actual pure compiler metadata at every image position.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_048 : PureForms.blockCheck 48 = true := by decide +kernel
theorem chunk_049 : PureForms.blockCheck 49 = true := by decide +kernel
theorem chunk_050 : PureForms.blockCheck 50 = true := by decide +kernel
theorem chunk_051 : PureForms.blockCheck 51 = true := by decide +kernel
theorem chunk_052 : PureForms.blockCheck 52 = true := by decide +kernel
theorem chunk_053 : PureForms.blockCheck 53 = true := by decide +kernel
theorem chunk_054 : PureForms.blockCheck 54 = true := by decide +kernel
theorem chunk_055 : PureForms.blockCheck 55 = true := by decide +kernel
theorem chunk_056 : PureForms.blockCheck 56 = true := by decide +kernel
theorem chunk_057 : PureForms.blockCheck 57 = true := by decide +kernel
theorem chunk_058 : PureForms.blockCheck 58 = true := by decide +kernel
theorem chunk_059 : PureForms.blockCheck 59 = true := by decide +kernel
theorem chunk_060 : PureForms.blockCheck 60 = true := by decide +kernel
theorem chunk_061 : PureForms.blockCheck 61 = true := by decide +kernel
theorem chunk_062 : PureForms.blockCheck 62 = true := by decide +kernel
theorem chunk_063 : PureForms.blockCheck 63 = true := by decide +kernel

end SClean.PureFormsFacts
