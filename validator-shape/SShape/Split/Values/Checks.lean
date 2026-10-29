import SShape.Split.Values.Checks.G00
import SShape.Split.Values.Checks.G01
import SShape.Split.Values.Checks.G02
import SShape.Split.Values.Checks.G03
import SShape.Split.Values.Checks.G04
import SShape.Split.Values.Checks.G05
import SShape.Split.Values.Checks.G06
import SShape.Split.Values.Checks.G07
import SShape.Split.Values.Checks.G08
import SShape.Split.Values.Checks.O00
import SShape.Split.Values.Checks.O01
import SShape.Split.Values.Checks.O02
import SShape.Split.Values.Checks.O03
import SShape.Split.Values.Checks.O04
import SShape.Split.Values.Checks.O05
import SShape.Split.Values.Checks.O06
import SShape.Split.Values.Checks.O07
import SShape.Split.Values.Checks.O08
import SShape.Split.Values.Checks.O09
import SShape.Split.Values.Checks.O10
import SShape.Split.Values.Checks.O11

-- @ref LLP 0002.003#34-producers — total access to independently checked literal rows.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
attribute [local irreducible] demands Certificate.proposal

theorem site_chunks (chunk : Nat) (bound : chunk < 70) : siteChunk chunk = true := by
  match chunk with
  | 0 => exact Checks.g_000
  | 1 => exact Checks.g_001
  | 2 => exact Checks.g_002
  | 3 => exact Checks.g_003
  | 4 => exact Checks.g_004
  | 5 => exact Checks.g_005
  | 6 => exact Checks.g_006
  | 7 => exact Checks.g_007
  | 8 => exact Checks.g_008
  | 9 => exact Checks.g_009
  | 10 => exact Checks.g_010
  | 11 => exact Checks.g_011
  | 12 => exact Checks.g_012
  | 13 => exact Checks.g_013
  | 14 => exact Checks.g_014
  | 15 => exact Checks.g_015
  | 16 => exact Checks.g_016
  | 17 => exact Checks.g_017
  | 18 => exact Checks.g_018
  | 19 => exact Checks.g_019
  | 20 => exact Checks.g_020
  | 21 => exact Checks.g_021
  | 22 => exact Checks.g_022
  | 23 => exact Checks.g_023
  | 24 => exact Checks.g_024
  | 25 => exact Checks.g_025
  | 26 => exact Checks.g_026
  | 27 => exact Checks.g_027
  | 28 => exact Checks.g_028
  | 29 => exact Checks.g_029
  | 30 => exact Checks.g_030
  | 31 => exact Checks.g_031
  | 32 => exact Checks.g_032
  | 33 => exact Checks.g_033
  | 34 => exact Checks.g_034
  | 35 => exact Checks.g_035
  | 36 => exact Checks.g_036
  | 37 => exact Checks.g_037
  | 38 => exact Checks.g_038
  | 39 => exact Checks.g_039
  | 40 => exact Checks.g_040
  | 41 => exact Checks.g_041
  | 42 => exact Checks.g_042
  | 43 => exact Checks.g_043
  | 44 => exact Checks.g_044
  | 45 => exact Checks.g_045
  | 46 => exact Checks.g_046
  | 47 => exact Checks.g_047
  | 48 => exact Checks.g_048
  | 49 => exact Checks.g_049
  | 50 => exact Checks.g_050
  | 51 => exact Checks.g_051
  | 52 => exact Checks.g_052
  | 53 => exact Checks.g_053
  | 54 => exact Checks.g_054
  | 55 => exact Checks.g_055
  | 56 => exact Checks.g_056
  | 57 => exact Checks.g_057
  | 58 => exact Checks.g_058
  | 59 => exact Checks.g_059
  | 60 => exact Checks.g_060
  | 61 => exact Checks.g_061
  | 62 => exact Checks.g_062
  | 63 => exact Checks.g_063
  | 64 => exact Checks.g_064
  | 65 => exact Checks.g_065
  | 66 => exact Checks.g_066
  | 67 => exact Checks.g_067
  | 68 => exact Checks.g_068
  | 69 => exact Checks.g_069
  | n+70 => omega

theorem old_chunks (chunk : Nat) (bound : chunk < 95) : oldReturnChunk chunk = true := by
  match chunk with
  | 0 => exact Checks.o_000
  | 1 => exact Checks.o_001
  | 2 => exact Checks.o_002
  | 3 => exact Checks.o_003
  | 4 => exact Checks.o_004
  | 5 => exact Checks.o_005
  | 6 => exact Checks.o_006
  | 7 => exact Checks.o_007
  | 8 => exact Checks.o_008
  | 9 => exact Checks.o_009
  | 10 => exact Checks.o_010
  | 11 => exact Checks.o_011
  | 12 => exact Checks.o_012
  | 13 => exact Checks.o_013
  | 14 => exact Checks.o_014
  | 15 => exact Checks.o_015
  | 16 => exact Checks.o_016
  | 17 => exact Checks.o_017
  | 18 => exact Checks.o_018
  | 19 => exact Checks.o_019
  | 20 => exact Checks.o_020
  | 21 => exact Checks.o_021
  | 22 => exact Checks.o_022
  | 23 => exact Checks.o_023
  | 24 => exact Checks.o_024
  | 25 => exact Checks.o_025
  | 26 => exact Checks.o_026
  | 27 => exact Checks.o_027
  | 28 => exact Checks.o_028
  | 29 => exact Checks.o_029
  | 30 => exact Checks.o_030
  | 31 => exact Checks.o_031
  | 32 => exact Checks.o_032
  | 33 => exact Checks.o_033
  | 34 => exact Checks.o_034
  | 35 => exact Checks.o_035
  | 36 => exact Checks.o_036
  | 37 => exact Checks.o_037
  | 38 => exact Checks.o_038
  | 39 => exact Checks.o_039
  | 40 => exact Checks.o_040
  | 41 => exact Checks.o_041
  | 42 => exact Checks.o_042
  | 43 => exact Checks.o_043
  | 44 => exact Checks.o_044
  | 45 => exact Checks.o_045
  | 46 => exact Checks.o_046
  | 47 => exact Checks.o_047
  | 48 => exact Checks.o_048
  | 49 => exact Checks.o_049
  | 50 => exact Checks.o_050
  | 51 => exact Checks.o_051
  | 52 => exact Checks.o_052
  | 53 => exact Checks.o_053
  | 54 => exact Checks.o_054
  | 55 => exact Checks.o_055
  | 56 => exact Checks.o_056
  | 57 => exact Checks.o_057
  | 58 => exact Checks.o_058
  | 59 => exact Checks.o_059
  | 60 => exact Checks.o_060
  | 61 => exact Checks.o_061
  | 62 => exact Checks.o_062
  | 63 => exact Checks.o_063
  | 64 => exact Checks.o_064
  | 65 => exact Checks.o_065
  | 66 => exact Checks.o_066
  | 67 => exact Checks.o_067
  | 68 => exact Checks.o_068
  | 69 => exact Checks.o_069
  | 70 => exact Checks.o_070
  | 71 => exact Checks.o_071
  | 72 => exact Checks.o_072
  | 73 => exact Checks.o_073
  | 74 => exact Checks.o_074
  | 75 => exact Checks.o_075
  | 76 => exact Checks.o_076
  | 77 => exact Checks.o_077
  | 78 => exact Checks.o_078
  | 79 => exact Checks.o_079
  | 80 => exact Checks.o_080
  | 81 => exact Checks.o_081
  | 82 => exact Checks.o_082
  | 83 => exact Checks.o_083
  | 84 => exact Checks.o_084
  | 85 => exact Checks.o_085
  | 86 => exact Checks.o_086
  | 87 => exact Checks.o_087
  | 88 => exact Checks.o_088
  | 89 => exact Checks.o_089
  | 90 => exact Checks.o_090
  | 91 => exact Checks.o_091
  | 92 => exact Checks.o_092
  | 93 => exact Checks.o_093
  | 94 => exact Checks.o_094
  | n+95 => omega

theorem site_checked (index : Nat) (bound : index < 4419) : siteCheck index = true := by
  have checked := site_chunks (index/64) (by omega)
  have item := List.all_eq_true.mp checked (index%64) (List.mem_range.mpr (show index%64 < min 64 (4419-64*(index/64)) by omega))
  have restore : 64*(index/64)+index%64 = index := by omega
  simpa only [restore] using item

theorem old_checked (index : Nat) (bound : index < 6027) : oldReturnCheck index = true := by
  have checked := old_chunks (index/64) (by omega)
  have item := List.all_eq_true.mp checked (index%64) (List.mem_range.mpr (show index%64 < min 64 (6027-64*(index/64)) by omega))
  have restore : 64*(index/64)+index%64 = index := by omega
  simpa only [restore] using item
end SShape.Split.Values
