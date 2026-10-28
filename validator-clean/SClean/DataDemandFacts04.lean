import SClean.DataDemand

namespace SClean.DataDemandFacts
-- @ref LLP 0002.003#34-producers — kernel-check disjoint scalar and link-origin demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem source_128 : DataDemand.sourceCheck 128 = true := by decide +kernel
theorem source_129 : DataDemand.sourceCheck 129 = true := by decide +kernel
theorem source_130 : DataDemand.sourceCheck 130 = true := by decide +kernel
theorem source_131 : DataDemand.sourceCheck 131 = true := by decide +kernel
theorem source_132 : DataDemand.sourceCheck 132 = true := by decide +kernel
theorem source_133 : DataDemand.sourceCheck 133 = true := by decide +kernel
theorem source_134 : DataDemand.sourceCheck 134 = true := by decide +kernel
theorem target_000 : DataDemand.targetCheck 0 = true := by decide +kernel
theorem target_001 : DataDemand.targetCheck 1 = true := by decide +kernel
theorem target_002 : DataDemand.targetCheck 2 = true := by decide +kernel
theorem target_003 : DataDemand.targetCheck 3 = true := by decide +kernel
theorem target_004 : DataDemand.targetCheck 4 = true := by decide +kernel
theorem target_005 : DataDemand.targetCheck 5 = true := by decide +kernel
theorem target_006 : DataDemand.targetCheck 6 = true := by decide +kernel
theorem target_007 : DataDemand.targetCheck 7 = true := by decide +kernel
theorem target_008 : DataDemand.targetCheck 8 = true := by decide +kernel
theorem target_009 : DataDemand.targetCheck 9 = true := by decide +kernel
theorem target_010 : DataDemand.targetCheck 10 = true := by decide +kernel
theorem target_011 : DataDemand.targetCheck 11 = true := by decide +kernel
theorem target_012 : DataDemand.targetCheck 12 = true := by decide +kernel
theorem target_013 : DataDemand.targetCheck 13 = true := by decide +kernel
theorem target_014 : DataDemand.targetCheck 14 = true := by decide +kernel
theorem target_015 : DataDemand.targetCheck 15 = true := by decide +kernel
theorem target_016 : DataDemand.targetCheck 16 = true := by decide +kernel
theorem target_017 : DataDemand.targetCheck 17 = true := by decide +kernel
theorem target_018 : DataDemand.targetCheck 18 = true := by decide +kernel
theorem target_019 : DataDemand.targetCheck 19 = true := by decide +kernel
theorem target_020 : DataDemand.targetCheck 20 = true := by decide +kernel
theorem target_021 : DataDemand.targetCheck 21 = true := by decide +kernel
theorem target_022 : DataDemand.targetCheck 22 = true := by decide +kernel
theorem target_023 : DataDemand.targetCheck 23 = true := by decide +kernel
theorem target_024 : DataDemand.targetCheck 24 = true := by decide +kernel

end SClean.DataDemandFacts
