import SClean.PureForms

namespace SClean.PureFormsFacts
-- @ref LLP 0002.003#34-producers — check actual pure compiler metadata at every image position.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem chunk_016 : PureForms.blockCheck 16 = true := by decide +kernel
theorem chunk_017 : PureForms.blockCheck 17 = true := by decide +kernel
theorem chunk_018 : PureForms.blockCheck 18 = true := by decide +kernel
theorem chunk_019 : PureForms.blockCheck 19 = true := by decide +kernel
theorem chunk_020 : PureForms.blockCheck 20 = true := by decide +kernel
theorem chunk_021 : PureForms.blockCheck 21 = true := by decide +kernel
theorem chunk_022 : PureForms.blockCheck 22 = true := by decide +kernel
theorem chunk_023 : PureForms.blockCheck 23 = true := by decide +kernel
theorem chunk_024 : PureForms.blockCheck 24 = true := by decide +kernel
theorem chunk_025 : PureForms.blockCheck 25 = true := by decide +kernel
theorem chunk_026 : PureForms.blockCheck 26 = true := by decide +kernel
theorem chunk_027 : PureForms.blockCheck 27 = true := by decide +kernel
theorem chunk_028 : PureForms.blockCheck 28 = true := by decide +kernel
theorem chunk_029 : PureForms.blockCheck 29 = true := by decide +kernel
theorem chunk_030 : PureForms.blockCheck 30 = true := by decide +kernel
theorem chunk_031 : PureForms.blockCheck 31 = true := by decide +kernel

end SClean.PureFormsFacts
