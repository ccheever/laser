import SClean.Split.Memory.Cleanup.Form

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[observed] These constructor checks cover all 8,985 source coordinates.
-- @ref LLP 0002.003#34-producers — kernel-check the local semantic rule's finite constructor restrictions.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem form_chunk_000 : formChunk 0 = true := by decide +kernel
theorem form_chunk_001 : formChunk 1 = true := by decide +kernel
theorem form_chunk_002 : formChunk 2 = true := by decide +kernel
theorem form_chunk_003 : formChunk 3 = true := by decide +kernel
theorem form_chunk_004 : formChunk 4 = true := by decide +kernel
theorem form_chunk_005 : formChunk 5 = true := by decide +kernel
theorem form_chunk_006 : formChunk 6 = true := by decide +kernel
theorem form_chunk_007 : formChunk 7 = true := by decide +kernel
theorem form_chunk_008 : formChunk 8 = true := by decide +kernel
theorem form_chunk_009 : formChunk 9 = true := by decide +kernel
theorem form_chunk_010 : formChunk 10 = true := by decide +kernel
theorem form_chunk_011 : formChunk 11 = true := by decide +kernel
theorem form_chunk_012 : formChunk 12 = true := by decide +kernel
theorem form_chunk_013 : formChunk 13 = true := by decide +kernel
theorem form_chunk_014 : formChunk 14 = true := by decide +kernel
theorem form_chunk_015 : formChunk 15 = true := by decide +kernel
theorem form_chunk_016 : formChunk 16 = true := by decide +kernel
theorem form_chunk_017 : formChunk 17 = true := by decide +kernel
theorem form_chunk_018 : formChunk 18 = true := by decide +kernel
theorem form_chunk_019 : formChunk 19 = true := by decide +kernel
theorem form_chunk_020 : formChunk 20 = true := by decide +kernel
theorem form_chunk_021 : formChunk 21 = true := by decide +kernel
theorem form_chunk_022 : formChunk 22 = true := by decide +kernel
theorem form_chunk_023 : formChunk 23 = true := by decide +kernel
theorem form_chunk_024 : formChunk 24 = true := by decide +kernel
theorem form_chunk_025 : formChunk 25 = true := by decide +kernel
theorem form_chunk_026 : formChunk 26 = true := by decide +kernel
theorem form_chunk_027 : formChunk 27 = true := by decide +kernel
theorem form_chunk_028 : formChunk 28 = true := by decide +kernel
theorem form_chunk_029 : formChunk 29 = true := by decide +kernel
theorem form_chunk_030 : formChunk 30 = true := by decide +kernel
theorem form_chunk_031 : formChunk 31 = true := by decide +kernel
theorem form_chunk_032 : formChunk 32 = true := by decide +kernel
theorem form_chunk_033 : formChunk 33 = true := by decide +kernel
theorem form_chunk_034 : formChunk 34 = true := by decide +kernel
theorem form_chunk_035 : formChunk 35 = true := by decide +kernel
theorem form_chunk_036 : formChunk 36 = true := by decide +kernel
theorem form_chunk_037 : formChunk 37 = true := by decide +kernel
theorem form_chunk_038 : formChunk 38 = true := by decide +kernel
theorem form_chunk_039 : formChunk 39 = true := by decide +kernel
theorem form_chunk_040 : formChunk 40 = true := by decide +kernel
theorem form_chunk_041 : formChunk 41 = true := by decide +kernel
theorem form_chunk_042 : formChunk 42 = true := by decide +kernel
theorem form_chunk_043 : formChunk 43 = true := by decide +kernel
theorem form_chunk_044 : formChunk 44 = true := by decide +kernel
theorem form_chunk_045 : formChunk 45 = true := by decide +kernel
theorem form_chunk_046 : formChunk 46 = true := by decide +kernel
theorem form_chunk_047 : formChunk 47 = true := by decide +kernel
theorem form_chunk_048 : formChunk 48 = true := by decide +kernel
theorem form_chunk_049 : formChunk 49 = true := by decide +kernel
theorem form_chunk_050 : formChunk 50 = true := by decide +kernel
theorem form_chunk_051 : formChunk 51 = true := by decide +kernel
theorem form_chunk_052 : formChunk 52 = true := by decide +kernel
theorem form_chunk_053 : formChunk 53 = true := by decide +kernel
theorem form_chunk_054 : formChunk 54 = true := by decide +kernel
theorem form_chunk_055 : formChunk 55 = true := by decide +kernel
theorem form_chunk_056 : formChunk 56 = true := by decide +kernel
theorem form_chunk_057 : formChunk 57 = true := by decide +kernel
theorem form_chunk_058 : formChunk 58 = true := by decide +kernel
theorem form_chunk_059 : formChunk 59 = true := by decide +kernel
theorem form_chunk_060 : formChunk 60 = true := by decide +kernel
theorem form_chunk_061 : formChunk 61 = true := by decide +kernel
theorem form_chunk_062 : formChunk 62 = true := by decide +kernel
theorem form_chunk_063 : formChunk 63 = true := by decide +kernel
theorem form_chunk_064 : formChunk 64 = true := by decide +kernel
theorem form_chunk_065 : formChunk 65 = true := by decide +kernel
theorem form_chunk_066 : formChunk 66 = true := by decide +kernel
theorem form_chunk_067 : formChunk 67 = true := by decide +kernel
theorem form_chunk_068 : formChunk 68 = true := by decide +kernel
theorem form_chunk_069 : formChunk 69 = true := by decide +kernel
theorem form_chunk_070 : formChunk 70 = true := by decide +kernel
theorem form_chunk_071 : formChunk 71 = true := by decide +kernel
theorem form_chunk_072 : formChunk 72 = true := by decide +kernel
theorem form_chunk_073 : formChunk 73 = true := by decide +kernel
theorem form_chunk_074 : formChunk 74 = true := by decide +kernel
theorem form_chunk_075 : formChunk 75 = true := by decide +kernel
theorem form_chunk_076 : formChunk 76 = true := by decide +kernel
theorem form_chunk_077 : formChunk 77 = true := by decide +kernel
theorem form_chunk_078 : formChunk 78 = true := by decide +kernel
theorem form_chunk_079 : formChunk 79 = true := by decide +kernel
theorem form_chunk_080 : formChunk 80 = true := by decide +kernel
theorem form_chunk_081 : formChunk 81 = true := by decide +kernel
theorem form_chunk_082 : formChunk 82 = true := by decide +kernel
theorem form_chunk_083 : formChunk 83 = true := by decide +kernel
theorem form_chunk_084 : formChunk 84 = true := by decide +kernel
theorem form_chunk_085 : formChunk 85 = true := by decide +kernel
theorem form_chunk_086 : formChunk 86 = true := by decide +kernel
theorem form_chunk_087 : formChunk 87 = true := by decide +kernel
theorem form_chunk_088 : formChunk 88 = true := by decide +kernel
theorem form_chunk_089 : formChunk 89 = true := by decide +kernel
theorem form_chunk_090 : formChunk 90 = true := by decide +kernel
theorem form_chunk_091 : formChunk 91 = true := by decide +kernel
theorem form_chunk_092 : formChunk 92 = true := by decide +kernel
theorem form_chunk_093 : formChunk 93 = true := by decide +kernel
theorem form_chunk_094 : formChunk 94 = true := by decide +kernel
theorem form_chunk_095 : formChunk 95 = true := by decide +kernel
theorem form_chunk_096 : formChunk 96 = true := by decide +kernel
theorem form_chunk_097 : formChunk 97 = true := by decide +kernel
theorem form_chunk_098 : formChunk 98 = true := by decide +kernel
theorem form_chunk_099 : formChunk 99 = true := by decide +kernel
theorem form_chunk_100 : formChunk 100 = true := by decide +kernel
theorem form_chunk_101 : formChunk 101 = true := by decide +kernel
theorem form_chunk_102 : formChunk 102 = true := by decide +kernel
theorem form_chunk_103 : formChunk 103 = true := by decide +kernel
theorem form_chunk_104 : formChunk 104 = true := by decide +kernel
theorem form_chunk_105 : formChunk 105 = true := by decide +kernel
theorem form_chunk_106 : formChunk 106 = true := by decide +kernel
theorem form_chunk_107 : formChunk 107 = true := by decide +kernel
theorem form_chunk_108 : formChunk 108 = true := by decide +kernel
theorem form_chunk_109 : formChunk 109 = true := by decide +kernel
theorem form_chunk_110 : formChunk 110 = true := by decide +kernel
theorem form_chunk_111 : formChunk 111 = true := by decide +kernel
theorem form_chunk_112 : formChunk 112 = true := by decide +kernel
theorem form_chunk_113 : formChunk 113 = true := by decide +kernel
theorem form_chunk_114 : formChunk 114 = true := by decide +kernel
theorem form_chunk_115 : formChunk 115 = true := by decide +kernel
theorem form_chunk_116 : formChunk 116 = true := by decide +kernel
theorem form_chunk_117 : formChunk 117 = true := by decide +kernel
theorem form_chunk_118 : formChunk 118 = true := by decide +kernel
theorem form_chunk_119 : formChunk 119 = true := by decide +kernel
theorem form_chunk_120 : formChunk 120 = true := by decide +kernel
theorem form_chunk_121 : formChunk 121 = true := by decide +kernel
theorem form_chunk_122 : formChunk 122 = true := by decide +kernel
theorem form_chunk_123 : formChunk 123 = true := by decide +kernel
theorem form_chunk_124 : formChunk 124 = true := by decide +kernel
theorem form_chunk_125 : formChunk 125 = true := by decide +kernel
theorem form_chunk_126 : formChunk 126 = true := by decide +kernel
theorem form_chunk_127 : formChunk 127 = true := by decide +kernel
theorem form_chunk_128 : formChunk 128 = true := by decide +kernel
theorem form_chunk_129 : formChunk 129 = true := by decide +kernel
theorem form_chunk_130 : formChunk 130 = true := by decide +kernel
theorem form_chunk_131 : formChunk 131 = true := by decide +kernel
theorem form_chunk_132 : formChunk 132 = true := by decide +kernel
theorem form_chunk_133 : formChunk 133 = true := by decide +kernel
theorem form_chunk_134 : formChunk 134 = true := by decide +kernel
theorem form_chunk_135 : formChunk 135 = true := by decide +kernel
theorem form_chunk_136 : formChunk 136 = true := by decide +kernel
theorem form_chunk_137 : formChunk 137 = true := by decide +kernel
theorem form_chunk_138 : formChunk 138 = true := by decide +kernel
theorem form_chunk_139 : formChunk 139 = true := by decide +kernel
theorem form_chunk_140 : formChunk 140 = true := by decide +kernel

set_option maxHeartbeats 1000000 in
theorem form_chunks (chunk : Nat) (bound : chunk < 141) : formChunk chunk = true := by
  match chunk with
  | 0 => exact form_chunk_000
  | 1 => exact form_chunk_001
  | 2 => exact form_chunk_002
  | 3 => exact form_chunk_003
  | 4 => exact form_chunk_004
  | 5 => exact form_chunk_005
  | 6 => exact form_chunk_006
  | 7 => exact form_chunk_007
  | 8 => exact form_chunk_008
  | 9 => exact form_chunk_009
  | 10 => exact form_chunk_010
  | 11 => exact form_chunk_011
  | 12 => exact form_chunk_012
  | 13 => exact form_chunk_013
  | 14 => exact form_chunk_014
  | 15 => exact form_chunk_015
  | 16 => exact form_chunk_016
  | 17 => exact form_chunk_017
  | 18 => exact form_chunk_018
  | 19 => exact form_chunk_019
  | 20 => exact form_chunk_020
  | 21 => exact form_chunk_021
  | 22 => exact form_chunk_022
  | 23 => exact form_chunk_023
  | 24 => exact form_chunk_024
  | 25 => exact form_chunk_025
  | 26 => exact form_chunk_026
  | 27 => exact form_chunk_027
  | 28 => exact form_chunk_028
  | 29 => exact form_chunk_029
  | 30 => exact form_chunk_030
  | 31 => exact form_chunk_031
  | 32 => exact form_chunk_032
  | 33 => exact form_chunk_033
  | 34 => exact form_chunk_034
  | 35 => exact form_chunk_035
  | 36 => exact form_chunk_036
  | 37 => exact form_chunk_037
  | 38 => exact form_chunk_038
  | 39 => exact form_chunk_039
  | 40 => exact form_chunk_040
  | 41 => exact form_chunk_041
  | 42 => exact form_chunk_042
  | 43 => exact form_chunk_043
  | 44 => exact form_chunk_044
  | 45 => exact form_chunk_045
  | 46 => exact form_chunk_046
  | 47 => exact form_chunk_047
  | 48 => exact form_chunk_048
  | 49 => exact form_chunk_049
  | 50 => exact form_chunk_050
  | 51 => exact form_chunk_051
  | 52 => exact form_chunk_052
  | 53 => exact form_chunk_053
  | 54 => exact form_chunk_054
  | 55 => exact form_chunk_055
  | 56 => exact form_chunk_056
  | 57 => exact form_chunk_057
  | 58 => exact form_chunk_058
  | 59 => exact form_chunk_059
  | 60 => exact form_chunk_060
  | 61 => exact form_chunk_061
  | 62 => exact form_chunk_062
  | 63 => exact form_chunk_063
  | 64 => exact form_chunk_064
  | 65 => exact form_chunk_065
  | 66 => exact form_chunk_066
  | 67 => exact form_chunk_067
  | 68 => exact form_chunk_068
  | 69 => exact form_chunk_069
  | 70 => exact form_chunk_070
  | 71 => exact form_chunk_071
  | 72 => exact form_chunk_072
  | 73 => exact form_chunk_073
  | 74 => exact form_chunk_074
  | 75 => exact form_chunk_075
  | 76 => exact form_chunk_076
  | 77 => exact form_chunk_077
  | 78 => exact form_chunk_078
  | 79 => exact form_chunk_079
  | 80 => exact form_chunk_080
  | 81 => exact form_chunk_081
  | 82 => exact form_chunk_082
  | 83 => exact form_chunk_083
  | 84 => exact form_chunk_084
  | 85 => exact form_chunk_085
  | 86 => exact form_chunk_086
  | 87 => exact form_chunk_087
  | 88 => exact form_chunk_088
  | 89 => exact form_chunk_089
  | 90 => exact form_chunk_090
  | 91 => exact form_chunk_091
  | 92 => exact form_chunk_092
  | 93 => exact form_chunk_093
  | 94 => exact form_chunk_094
  | 95 => exact form_chunk_095
  | 96 => exact form_chunk_096
  | 97 => exact form_chunk_097
  | 98 => exact form_chunk_098
  | 99 => exact form_chunk_099
  | 100 => exact form_chunk_100
  | 101 => exact form_chunk_101
  | 102 => exact form_chunk_102
  | 103 => exact form_chunk_103
  | 104 => exact form_chunk_104
  | 105 => exact form_chunk_105
  | 106 => exact form_chunk_106
  | 107 => exact form_chunk_107
  | 108 => exact form_chunk_108
  | 109 => exact form_chunk_109
  | 110 => exact form_chunk_110
  | 111 => exact form_chunk_111
  | 112 => exact form_chunk_112
  | 113 => exact form_chunk_113
  | 114 => exact form_chunk_114
  | 115 => exact form_chunk_115
  | 116 => exact form_chunk_116
  | 117 => exact form_chunk_117
  | 118 => exact form_chunk_118
  | 119 => exact form_chunk_119
  | 120 => exact form_chunk_120
  | 121 => exact form_chunk_121
  | 122 => exact form_chunk_122
  | 123 => exact form_chunk_123
  | 124 => exact form_chunk_124
  | 125 => exact form_chunk_125
  | 126 => exact form_chunk_126
  | 127 => exact form_chunk_127
  | 128 => exact form_chunk_128
  | 129 => exact form_chunk_129
  | 130 => exact form_chunk_130
  | 131 => exact form_chunk_131
  | 132 => exact form_chunk_132
  | 133 => exact form_chunk_133
  | 134 => exact form_chunk_134
  | 135 => exact form_chunk_135
  | 136 => exact form_chunk_136
  | 137 => exact form_chunk_137
  | 138 => exact form_chunk_138
  | 139 => exact form_chunk_139
  | 140 => exact form_chunk_140
  | n+141 => omega

set_option maxHeartbeats 1000000 in
theorem row_form (index : Nat) (bound : index < 8985) :
    formCheck (Position.source index)
      (if Position.kept index then some (Position.target (Position.point index)) else none) = true := by
  have checked := form_chunks (index/64) (by omega)
  unfold formChunk at checked
  have offsetBound : index%64 < (Array.range (min 64 (8985-64*(index/64)))).size := by
    simp only [Array.size_range]
    omega
  have found := Array.all_eq_true.mp checked (index%64) offsetBound
  rw [Array.getElem_range] at found
  have same : 64*(index/64)+index%64 = index := by omega
  simpa only [same] using found

#print axioms row_form
end SClean.Split.Memory.Cleanup
