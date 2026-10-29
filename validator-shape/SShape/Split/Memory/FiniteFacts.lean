import SShape.Split.Memory.Finite0
import SShape.Split.Memory.Finite1
import SShape.Split.Memory.Finite2
import SShape.Split.Memory.Finite3
import SShape.Split.Memory.Finite4

-- @ref LLP 0002.003#34-producers — total access to the bounded kernel reductions.
namespace SShape.Split.Memory.Demand
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
attribute [local irreducible] proposal

theorem chunk_checked (n : Nat) (bound : n < 70) : chunk n = true := by
  match n with
  | 0 => exact chunk_000
  | 1 => exact chunk_001
  | 2 => exact chunk_002
  | 3 => exact chunk_003
  | 4 => exact chunk_004
  | 5 => exact chunk_005
  | 6 => exact chunk_006
  | 7 => exact chunk_007
  | 8 => exact chunk_008
  | 9 => exact chunk_009
  | 10 => exact chunk_010
  | 11 => exact chunk_011
  | 12 => exact chunk_012
  | 13 => exact chunk_013
  | 14 => exact chunk_014
  | 15 => exact chunk_015
  | 16 => exact chunk_016
  | 17 => exact chunk_017
  | 18 => exact chunk_018
  | 19 => exact chunk_019
  | 20 => exact chunk_020
  | 21 => exact chunk_021
  | 22 => exact chunk_022
  | 23 => exact chunk_023
  | 24 => exact chunk_024
  | 25 => exact chunk_025
  | 26 => exact chunk_026
  | 27 => exact chunk_027
  | 28 => exact chunk_028
  | 29 => exact chunk_029
  | 30 => exact chunk_030
  | 31 => exact chunk_031
  | 32 => exact chunk_032
  | 33 => exact chunk_033
  | 34 => exact chunk_034
  | 35 => exact chunk_035
  | 36 => exact chunk_036
  | 37 => exact chunk_037
  | 38 => exact chunk_038
  | 39 => exact chunk_039
  | 40 => exact chunk_040
  | 41 => exact chunk_041
  | 42 => exact chunk_042
  | 43 => exact chunk_043
  | 44 => exact chunk_044
  | 45 => exact chunk_045
  | 46 => exact chunk_046
  | 47 => exact chunk_047
  | 48 => exact chunk_048
  | 49 => exact chunk_049
  | 50 => exact chunk_050
  | 51 => exact chunk_051
  | 52 => exact chunk_052
  | 53 => exact chunk_053
  | 54 => exact chunk_054
  | 55 => exact chunk_055
  | 56 => exact chunk_056
  | 57 => exact chunk_057
  | 58 => exact chunk_058
  | 59 => exact chunk_059
  | 60 => exact chunk_060
  | 61 => exact chunk_061
  | 62 => exact chunk_062
  | 63 => exact chunk_063
  | 64 => exact chunk_064
  | 65 => exact chunk_065
  | 66 => exact chunk_066
  | 67 => exact chunk_067
  | 68 => exact chunk_068
  | 69 => exact chunk_069
  | rest+70 => omega

theorem checked (index : Nat) (bound : index < 4419) : check index = true := by
  have group := chunk_checked (index/64) (by omega)
  have offset : index%64 ∈ List.range (min 64 (4419-64*(index/64))) := List.mem_range.mpr (by omega)
  have found := List.all_eq_true.mp group (index%64) offset
  have restore : 64*(index/64)+index%64 = index := by omega
  simpa only [restore] using found

end SShape.Split.Memory.Demand
