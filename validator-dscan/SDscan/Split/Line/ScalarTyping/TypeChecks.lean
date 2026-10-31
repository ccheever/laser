/- [observed] Local adaptation of the source-only descriptor monitor in the concurrent sc-dscan-helper worktree, 2026-10-31. Checked here independently; no other SDscan row module is imported. -/
import SDscan.Split.Line.ScalarTyping.TypeChecks.G08

/-! [observed] All finite source descriptor and return-set transfers are kernel checked. -/
namespace SDscan.Split.Line.ScalarTyping.Typing
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem metadata_checked : metadataCheck = true := by decide +kernel

theorem chunks_checked (chunk : Nat) (bound : chunk < 69) : chunkCheck chunk = true := by
  match chunk with
  | 0 => exact checked_000
  | 1 => exact checked_001
  | 2 => exact checked_002
  | 3 => exact checked_003
  | 4 => exact checked_004
  | 5 => exact checked_005
  | 6 => exact checked_006
  | 7 => exact checked_007
  | 8 => exact checked_008
  | 9 => exact checked_009
  | 10 => exact checked_010
  | 11 => exact checked_011
  | 12 => exact checked_012
  | 13 => exact checked_013
  | 14 => exact checked_014
  | 15 => exact checked_015
  | 16 => exact checked_016
  | 17 => exact checked_017
  | 18 => exact checked_018
  | 19 => exact checked_019
  | 20 => exact checked_020
  | 21 => exact checked_021
  | 22 => exact checked_022
  | 23 => exact checked_023
  | 24 => exact checked_024
  | 25 => exact checked_025
  | 26 => exact checked_026
  | 27 => exact checked_027
  | 28 => exact checked_028
  | 29 => exact checked_029
  | 30 => exact checked_030
  | 31 => exact checked_031
  | 32 => exact checked_032
  | 33 => exact checked_033
  | 34 => exact checked_034
  | 35 => exact checked_035
  | 36 => exact checked_036
  | 37 => exact checked_037
  | 38 => exact checked_038
  | 39 => exact checked_039
  | 40 => exact checked_040
  | 41 => exact checked_041
  | 42 => exact checked_042
  | 43 => exact checked_043
  | 44 => exact checked_044
  | 45 => exact checked_045
  | 46 => exact checked_046
  | 47 => exact checked_047
  | 48 => exact checked_048
  | 49 => exact checked_049
  | 50 => exact checked_050
  | 51 => exact checked_051
  | 52 => exact checked_052
  | 53 => exact checked_053
  | 54 => exact checked_054
  | 55 => exact checked_055
  | 56 => exact checked_056
  | 57 => exact checked_057
  | 58 => exact checked_058
  | 59 => exact checked_059
  | 60 => exact checked_060
  | 61 => exact checked_061
  | 62 => exact checked_062
  | 63 => exact checked_063
  | 64 => exact checked_064
  | 65 => exact checked_065
  | 66 => exact checked_066
  | 67 => exact checked_067
  | 68 => exact checked_068
  | n+69 => omega

theorem checked (index : Nat) (bound : index < 4359) : check index = true := by
  have whole := List.all_eq_true.mp (chunks_checked (index/64) (by omega)) (index%64) (by simp; omega)
  have eq : 64*(index/64)+index%64 = index := by omega
  simpa only [eq] using whole

#print axioms checked
end SDscan.Split.Line.ScalarTyping.Typing
