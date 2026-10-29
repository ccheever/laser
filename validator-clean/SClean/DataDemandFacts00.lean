import SClean.DataDemand

namespace SClean.DataDemandFacts
-- @ref LLP 0002.003#34-producers — kernel-check disjoint scalar and link-origin demand.
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem source_000 : DataDemand.sourceCheck 0 = true := by decide +kernel
theorem source_001 : DataDemand.sourceCheck 1 = true := by decide +kernel
theorem source_002 : DataDemand.sourceCheck 2 = true := by decide +kernel
theorem source_003 : DataDemand.sourceCheck 3 = true := by decide +kernel
theorem source_004 : DataDemand.sourceCheck 4 = true := by decide +kernel
theorem source_005 : DataDemand.sourceCheck 5 = true := by decide +kernel
theorem source_006 : DataDemand.sourceCheck 6 = true := by decide +kernel
theorem source_007 : DataDemand.sourceCheck 7 = true := by decide +kernel
theorem source_008 : DataDemand.sourceCheck 8 = true := by decide +kernel
theorem source_009 : DataDemand.sourceCheck 9 = true := by decide +kernel
theorem source_010 : DataDemand.sourceCheck 10 = true := by decide +kernel
theorem source_011 : DataDemand.sourceCheck 11 = true := by decide +kernel
theorem source_012 : DataDemand.sourceCheck 12 = true := by decide +kernel
theorem source_013 : DataDemand.sourceCheck 13 = true := by decide +kernel
theorem source_014 : DataDemand.sourceCheck 14 = true := by decide +kernel
theorem source_015 : DataDemand.sourceCheck 15 = true := by decide +kernel
theorem source_016 : DataDemand.sourceCheck 16 = true := by decide +kernel
theorem source_017 : DataDemand.sourceCheck 17 = true := by decide +kernel
theorem source_018 : DataDemand.sourceCheck 18 = true := by decide +kernel
theorem source_019 : DataDemand.sourceCheck 19 = true := by decide +kernel
theorem source_020 : DataDemand.sourceCheck 20 = true := by decide +kernel
theorem source_021 : DataDemand.sourceCheck 21 = true := by decide +kernel
theorem source_022 : DataDemand.sourceCheck 22 = true := by decide +kernel
theorem source_023 : DataDemand.sourceCheck 23 = true := by decide +kernel
theorem source_024 : DataDemand.sourceCheck 24 = true := by decide +kernel
theorem source_025 : DataDemand.sourceCheck 25 = true := by decide +kernel
theorem source_026 : DataDemand.sourceCheck 26 = true := by decide +kernel
theorem source_027 : DataDemand.sourceCheck 27 = true := by decide +kernel
theorem source_028 : DataDemand.sourceCheck 28 = true := by decide +kernel
theorem source_029 : DataDemand.sourceCheck 29 = true := by decide +kernel
theorem source_030 : DataDemand.sourceCheck 30 = true := by decide +kernel
theorem source_031 : DataDemand.sourceCheck 31 = true := by decide +kernel

end SClean.DataDemandFacts
