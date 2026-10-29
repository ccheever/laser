import SClean.DataDemand

namespace SClean.DataDemandFacts
-- @ref LLP 0002.003#34-producers — kernel-check disjoint scalar and link-origin demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem target_025 : DataDemand.targetCheck 25 = true := by decide +kernel
theorem target_026 : DataDemand.targetCheck 26 = true := by decide +kernel
theorem target_027 : DataDemand.targetCheck 27 = true := by decide +kernel
theorem target_028 : DataDemand.targetCheck 28 = true := by decide +kernel
theorem target_029 : DataDemand.targetCheck 29 = true := by decide +kernel
theorem target_030 : DataDemand.targetCheck 30 = true := by decide +kernel
theorem target_031 : DataDemand.targetCheck 31 = true := by decide +kernel
theorem target_032 : DataDemand.targetCheck 32 = true := by decide +kernel
theorem target_033 : DataDemand.targetCheck 33 = true := by decide +kernel
theorem target_034 : DataDemand.targetCheck 34 = true := by decide +kernel
theorem target_035 : DataDemand.targetCheck 35 = true := by decide +kernel
theorem target_036 : DataDemand.targetCheck 36 = true := by decide +kernel
theorem target_037 : DataDemand.targetCheck 37 = true := by decide +kernel
theorem target_038 : DataDemand.targetCheck 38 = true := by decide +kernel
theorem target_039 : DataDemand.targetCheck 39 = true := by decide +kernel
theorem target_040 : DataDemand.targetCheck 40 = true := by decide +kernel
theorem target_041 : DataDemand.targetCheck 41 = true := by decide +kernel
theorem target_042 : DataDemand.targetCheck 42 = true := by decide +kernel
theorem target_043 : DataDemand.targetCheck 43 = true := by decide +kernel
theorem target_044 : DataDemand.targetCheck 44 = true := by decide +kernel
theorem target_045 : DataDemand.targetCheck 45 = true := by decide +kernel
theorem target_046 : DataDemand.targetCheck 46 = true := by decide +kernel
theorem target_047 : DataDemand.targetCheck 47 = true := by decide +kernel
theorem target_048 : DataDemand.targetCheck 48 = true := by decide +kernel
theorem target_049 : DataDemand.targetCheck 49 = true := by decide +kernel
theorem target_050 : DataDemand.targetCheck 50 = true := by decide +kernel
theorem target_051 : DataDemand.targetCheck 51 = true := by decide +kernel
theorem target_052 : DataDemand.targetCheck 52 = true := by decide +kernel
theorem target_053 : DataDemand.targetCheck 53 = true := by decide +kernel
theorem target_054 : DataDemand.targetCheck 54 = true := by decide +kernel
theorem target_055 : DataDemand.targetCheck 55 = true := by decide +kernel
theorem target_056 : DataDemand.targetCheck 56 = true := by decide +kernel

end SClean.DataDemandFacts
