import STune.Split.Memory.Metadata
import STune.Sound

/-!
[inferred] Memory replay enters the actual callee. A return may choose any
real clean call continuation; its live-state checks cover this conservative
set. Concrete source return origins select its actual member later.
-- @ref LLP 0002.003#34-producers — check interprocedural successors against the actual typed clean image.
-/
namespace STune.Split.Memory.Edges
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def returns : List Nat := [142,244,319,874,2548,3004,3085,3189,3365,3587,3716,3833,3892,4016,4507,4591,4710,5038,5195,5347,5446]

def successors (index : Nat) (instruction : Instr) : List Nat :=
  match instruction with
  | .branch true offset => [(BitVec.ofNat 64 (4*index)+offset).toNat/4]
  | .branchReg .. => returns
  | _ => Checker.next index instruction

def check (index : Nat) : Bool :=
  decide ((ScalarReplay.site index).next = successors index (source index)) &&
  match source index with
  | .branch true _ => decide (index+1 ∈ returns)
  | _ => true

def chunk (number : Nat) : Bool :=
  (Array.range (min 64 (6027-64*number))).all (fun offset => check (64*number+offset))

theorem chunk_000 : chunk 0 = true := by decide +kernel
theorem chunk_001 : chunk 1 = true := by decide +kernel
theorem chunk_002 : chunk 2 = true := by decide +kernel
theorem chunk_003 : chunk 3 = true := by decide +kernel
theorem chunk_004 : chunk 4 = true := by decide +kernel
theorem chunk_005 : chunk 5 = true := by decide +kernel
theorem chunk_006 : chunk 6 = true := by decide +kernel
theorem chunk_007 : chunk 7 = true := by decide +kernel
theorem chunk_008 : chunk 8 = true := by decide +kernel
theorem chunk_009 : chunk 9 = true := by decide +kernel
theorem chunk_010 : chunk 10 = true := by decide +kernel
theorem chunk_011 : chunk 11 = true := by decide +kernel
theorem chunk_012 : chunk 12 = true := by decide +kernel
theorem chunk_013 : chunk 13 = true := by decide +kernel
theorem chunk_014 : chunk 14 = true := by decide +kernel
theorem chunk_015 : chunk 15 = true := by decide +kernel
theorem chunk_016 : chunk 16 = true := by decide +kernel
theorem chunk_017 : chunk 17 = true := by decide +kernel
theorem chunk_018 : chunk 18 = true := by decide +kernel
theorem chunk_019 : chunk 19 = true := by decide +kernel
theorem chunk_020 : chunk 20 = true := by decide +kernel
theorem chunk_021 : chunk 21 = true := by decide +kernel
theorem chunk_022 : chunk 22 = true := by decide +kernel
theorem chunk_023 : chunk 23 = true := by decide +kernel
theorem chunk_024 : chunk 24 = true := by decide +kernel
theorem chunk_025 : chunk 25 = true := by decide +kernel
theorem chunk_026 : chunk 26 = true := by decide +kernel
theorem chunk_027 : chunk 27 = true := by decide +kernel
theorem chunk_028 : chunk 28 = true := by decide +kernel
theorem chunk_029 : chunk 29 = true := by decide +kernel
theorem chunk_030 : chunk 30 = true := by decide +kernel
theorem chunk_031 : chunk 31 = true := by decide +kernel
theorem chunk_032 : chunk 32 = true := by decide +kernel
theorem chunk_033 : chunk 33 = true := by decide +kernel
theorem chunk_034 : chunk 34 = true := by decide +kernel
theorem chunk_035 : chunk 35 = true := by decide +kernel
theorem chunk_036 : chunk 36 = true := by decide +kernel
theorem chunk_037 : chunk 37 = true := by decide +kernel
theorem chunk_038 : chunk 38 = true := by decide +kernel
theorem chunk_039 : chunk 39 = true := by decide +kernel
theorem chunk_040 : chunk 40 = true := by decide +kernel
theorem chunk_041 : chunk 41 = true := by decide +kernel
theorem chunk_042 : chunk 42 = true := by decide +kernel
theorem chunk_043 : chunk 43 = true := by decide +kernel
theorem chunk_044 : chunk 44 = true := by decide +kernel
theorem chunk_045 : chunk 45 = true := by decide +kernel
theorem chunk_046 : chunk 46 = true := by decide +kernel
theorem chunk_047 : chunk 47 = true := by decide +kernel
theorem chunk_048 : chunk 48 = true := by decide +kernel
theorem chunk_049 : chunk 49 = true := by decide +kernel
theorem chunk_050 : chunk 50 = true := by decide +kernel
theorem chunk_051 : chunk 51 = true := by decide +kernel
theorem chunk_052 : chunk 52 = true := by decide +kernel
theorem chunk_053 : chunk 53 = true := by decide +kernel
theorem chunk_054 : chunk 54 = true := by decide +kernel
theorem chunk_055 : chunk 55 = true := by decide +kernel
theorem chunk_056 : chunk 56 = true := by decide +kernel
theorem chunk_057 : chunk 57 = true := by decide +kernel
theorem chunk_058 : chunk 58 = true := by decide +kernel
theorem chunk_059 : chunk 59 = true := by decide +kernel
theorem chunk_060 : chunk 60 = true := by decide +kernel
theorem chunk_061 : chunk 61 = true := by decide +kernel
theorem chunk_062 : chunk 62 = true := by decide +kernel
theorem chunk_063 : chunk 63 = true := by decide +kernel
theorem chunk_064 : chunk 64 = true := by decide +kernel
theorem chunk_065 : chunk 65 = true := by decide +kernel
theorem chunk_066 : chunk 66 = true := by decide +kernel
theorem chunk_067 : chunk 67 = true := by decide +kernel
theorem chunk_068 : chunk 68 = true := by decide +kernel
theorem chunk_069 : chunk 69 = true := by decide +kernel
theorem chunk_070 : chunk 70 = true := by decide +kernel
theorem chunk_071 : chunk 71 = true := by decide +kernel
theorem chunk_072 : chunk 72 = true := by decide +kernel
theorem chunk_073 : chunk 73 = true := by decide +kernel
theorem chunk_074 : chunk 74 = true := by decide +kernel
theorem chunk_075 : chunk 75 = true := by decide +kernel
theorem chunk_076 : chunk 76 = true := by decide +kernel
theorem chunk_077 : chunk 77 = true := by decide +kernel
theorem chunk_078 : chunk 78 = true := by decide +kernel
theorem chunk_079 : chunk 79 = true := by decide +kernel
theorem chunk_080 : chunk 80 = true := by decide +kernel
theorem chunk_081 : chunk 81 = true := by decide +kernel
theorem chunk_082 : chunk 82 = true := by decide +kernel
theorem chunk_083 : chunk 83 = true := by decide +kernel
theorem chunk_084 : chunk 84 = true := by decide +kernel
theorem chunk_085 : chunk 85 = true := by decide +kernel
theorem chunk_086 : chunk 86 = true := by decide +kernel
theorem chunk_087 : chunk 87 = true := by decide +kernel
theorem chunk_088 : chunk 88 = true := by decide +kernel
theorem chunk_089 : chunk 89 = true := by decide +kernel
theorem chunk_090 : chunk 90 = true := by decide +kernel
theorem chunk_091 : chunk 91 = true := by decide +kernel
theorem chunk_092 : chunk 92 = true := by decide +kernel
theorem chunk_093 : chunk 93 = true := by decide +kernel
theorem chunk_094 : chunk 94 = true := by decide +kernel

theorem chunk_checked (number : Nat) (bound : number < 95) : chunk number = true := by
  match number with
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
  | 70 => exact chunk_070
  | 71 => exact chunk_071
  | 72 => exact chunk_072
  | 73 => exact chunk_073
  | 74 => exact chunk_074
  | 75 => exact chunk_075
  | 76 => exact chunk_076
  | 77 => exact chunk_077
  | 78 => exact chunk_078
  | 79 => exact chunk_079
  | 80 => exact chunk_080
  | 81 => exact chunk_081
  | 82 => exact chunk_082
  | 83 => exact chunk_083
  | 84 => exact chunk_084
  | 85 => exact chunk_085
  | 86 => exact chunk_086
  | 87 => exact chunk_087
  | 88 => exact chunk_088
  | 89 => exact chunk_089
  | 90 => exact chunk_090
  | 91 => exact chunk_091
  | 92 => exact chunk_092
  | 93 => exact chunk_093
  | 94 => exact chunk_094
  | rest+95 => omega

theorem row_checked (index : Nat) (bound : index < 6027) : check index = true := by
  have all := Array.all_eq_true.mp (chunk_checked (index/64) (by omega)) (index%64)
    (by simp only [Array.size_range]; omega)
  rw [Array.getElem_range] at all
  have restore : 64*(index/64)+index%64 = index := by omega
  simpa only [restore] using all

theorem checked (index : Nat) (bound : index < 6027) :
    (ScalarReplay.site index).next = successors index (source index) := by
  have raw := row_checked index bound
  simp only [check,Bool.and_eq_true,decide_eq_true_eq] at raw
  exact raw.1

theorem call_return (index : Nat) (bound : index < 6027) (offset : Addr)
    (shape : source index = .branch true offset) : index+1 ∈ returns := by
  have raw := row_checked index bound
  simp only [check,shape,Bool.and_eq_true,decide_eq_true_eq] at raw
  exact raw.2

#print axioms checked
end STune.Split.Memory.Edges
