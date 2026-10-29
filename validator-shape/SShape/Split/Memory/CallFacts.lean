import SShape.Split.Memory.CallFinite0
import SShape.Split.Memory.CallFinite1
import SShape.Split.Memory.CallFinite2
import SShape.Split.Memory.CallFinite3
import SShape.Split.Memory.CallFinite4

-- @ref LLP 0002.003#34-producers — total access to checked call origins and whole-region boundaries.
namespace SShape.Split.Memory.Demand
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
attribute [local irreducible] proposal

theorem call_chunk_checked (n : Nat) (bound : n < 70) : callChunk n = true := by
  match n with
  | 0 => exact call_chunk_000
  | 1 => exact call_chunk_001
  | 2 => exact call_chunk_002
  | 3 => exact call_chunk_003
  | 4 => exact call_chunk_004
  | 5 => exact call_chunk_005
  | 6 => exact call_chunk_006
  | 7 => exact call_chunk_007
  | 8 => exact call_chunk_008
  | 9 => exact call_chunk_009
  | 10 => exact call_chunk_010
  | 11 => exact call_chunk_011
  | 12 => exact call_chunk_012
  | 13 => exact call_chunk_013
  | 14 => exact call_chunk_014
  | 15 => exact call_chunk_015
  | 16 => exact call_chunk_016
  | 17 => exact call_chunk_017
  | 18 => exact call_chunk_018
  | 19 => exact call_chunk_019
  | 20 => exact call_chunk_020
  | 21 => exact call_chunk_021
  | 22 => exact call_chunk_022
  | 23 => exact call_chunk_023
  | 24 => exact call_chunk_024
  | 25 => exact call_chunk_025
  | 26 => exact call_chunk_026
  | 27 => exact call_chunk_027
  | 28 => exact call_chunk_028
  | 29 => exact call_chunk_029
  | 30 => exact call_chunk_030
  | 31 => exact call_chunk_031
  | 32 => exact call_chunk_032
  | 33 => exact call_chunk_033
  | 34 => exact call_chunk_034
  | 35 => exact call_chunk_035
  | 36 => exact call_chunk_036
  | 37 => exact call_chunk_037
  | 38 => exact call_chunk_038
  | 39 => exact call_chunk_039
  | 40 => exact call_chunk_040
  | 41 => exact call_chunk_041
  | 42 => exact call_chunk_042
  | 43 => exact call_chunk_043
  | 44 => exact call_chunk_044
  | 45 => exact call_chunk_045
  | 46 => exact call_chunk_046
  | 47 => exact call_chunk_047
  | 48 => exact call_chunk_048
  | 49 => exact call_chunk_049
  | 50 => exact call_chunk_050
  | 51 => exact call_chunk_051
  | 52 => exact call_chunk_052
  | 53 => exact call_chunk_053
  | 54 => exact call_chunk_054
  | 55 => exact call_chunk_055
  | 56 => exact call_chunk_056
  | 57 => exact call_chunk_057
  | 58 => exact call_chunk_058
  | 59 => exact call_chunk_059
  | 60 => exact call_chunk_060
  | 61 => exact call_chunk_061
  | 62 => exact call_chunk_062
  | 63 => exact call_chunk_063
  | 64 => exact call_chunk_064
  | 65 => exact call_chunk_065
  | 66 => exact call_chunk_066
  | 67 => exact call_chunk_067
  | 68 => exact call_chunk_068
  | 69 => exact call_chunk_069
  | rest+70 => omega

theorem call_checked (i : Nat) (bound : i < 4419) : callCheck i = true := by
  have group := call_chunk_checked (i/64) (by omega)
  have found := List.all_eq_true.mp group (i%64) (List.mem_range.mpr (by omega))
  have restore : 64*(i/64)+i%64 = i := by omega
  simpa only [restore] using found

theorem call_return (i : Nat) (bound : i < 4419) (off : Addr) (shape : Certificate.source i = .branch true off) :
    i+1 ∈ proposal.calls := by
  have all := call_checked i bound
  unfold callCheck at all
  simp only [Bool.and_eq_true] at all
  have called := all.1
  rw [shape] at called
  exact of_decide_eq_true called

theorem next_boundary (i : Nat) (bound : i < 4419) (outside : interior i = false)
    (j : Nat) (member : j ∈ (row i).next) : interior j = false := by
  have all := call_checked i bound
  unfold callCheck at all
  simp only [Bool.and_eq_true] at all
  have edges := all.2
  rw [outside] at edges
  simp only [Bool.false_eq_true,↓reduceIte] at edges
  have found := List.all_eq_true.mp edges j member
  simpa only [Bool.not_eq_true' ] using found

end SShape.Split.Memory.Demand
