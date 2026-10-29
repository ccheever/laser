import STune.Split.Memory.Access

-- @ref LLP 0002.003#34-producers — bounded kernel checks of the preceding retained memory words.
namespace STune.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem identity_000 : precedentMemoryChunk 0 = true := by decide +kernel
theorem identity_001 : precedentMemoryChunk 1 = true := by decide +kernel
theorem identity_002 : precedentMemoryChunk 2 = true := by decide +kernel
theorem identity_003 : precedentMemoryChunk 3 = true := by decide +kernel
theorem identity_004 : precedentMemoryChunk 4 = true := by decide +kernel
theorem identity_005 : precedentMemoryChunk 5 = true := by decide +kernel
theorem identity_006 : precedentMemoryChunk 6 = true := by decide +kernel
theorem identity_007 : precedentMemoryChunk 7 = true := by decide +kernel
theorem identity_008 : precedentMemoryChunk 8 = true := by decide +kernel
theorem identity_009 : precedentMemoryChunk 9 = true := by decide +kernel
theorem identity_010 : precedentMemoryChunk 10 = true := by decide +kernel
theorem identity_011 : precedentMemoryChunk 11 = true := by decide +kernel
theorem identity_012 : precedentMemoryChunk 12 = true := by decide +kernel
theorem identity_013 : precedentMemoryChunk 13 = true := by decide +kernel
theorem identity_014 : precedentMemoryChunk 14 = true := by decide +kernel
theorem identity_015 : precedentMemoryChunk 15 = true := by decide +kernel
theorem identity_016 : precedentMemoryChunk 16 = true := by decide +kernel
theorem identity_017 : precedentMemoryChunk 17 = true := by decide +kernel
theorem identity_018 : precedentMemoryChunk 18 = true := by decide +kernel
theorem identity_019 : precedentMemoryChunk 19 = true := by decide +kernel
theorem identity_020 : precedentMemoryChunk 20 = true := by decide +kernel
theorem identity_021 : precedentMemoryChunk 21 = true := by decide +kernel
theorem identity_022 : precedentMemoryChunk 22 = true := by decide +kernel
theorem identity_023 : precedentMemoryChunk 23 = true := by decide +kernel
theorem identity_024 : precedentMemoryChunk 24 = true := by decide +kernel
theorem identity_025 : precedentMemoryChunk 25 = true := by decide +kernel
theorem identity_026 : precedentMemoryChunk 26 = true := by decide +kernel
theorem identity_027 : precedentMemoryChunk 27 = true := by decide +kernel
theorem identity_028 : precedentMemoryChunk 28 = true := by decide +kernel
theorem identity_029 : precedentMemoryChunk 29 = true := by decide +kernel
theorem identity_030 : precedentMemoryChunk 30 = true := by decide +kernel
theorem identity_031 : precedentMemoryChunk 31 = true := by decide +kernel
theorem identity_032 : precedentMemoryChunk 32 = true := by decide +kernel
theorem identity_033 : precedentMemoryChunk 33 = true := by decide +kernel
theorem identity_034 : precedentMemoryChunk 34 = true := by decide +kernel
theorem identity_035 : precedentMemoryChunk 35 = true := by decide +kernel
theorem identity_036 : precedentMemoryChunk 36 = true := by decide +kernel
theorem identity_037 : precedentMemoryChunk 37 = true := by decide +kernel
theorem identity_038 : precedentMemoryChunk 38 = true := by decide +kernel
theorem identity_039 : precedentMemoryChunk 39 = true := by decide +kernel
theorem identity_040 : precedentMemoryChunk 40 = true := by decide +kernel
theorem identity_041 : precedentMemoryChunk 41 = true := by decide +kernel
theorem identity_042 : precedentMemoryChunk 42 = true := by decide +kernel
theorem identity_043 : precedentMemoryChunk 43 = true := by decide +kernel
theorem identity_044 : precedentMemoryChunk 44 = true := by decide +kernel
theorem identity_045 : precedentMemoryChunk 45 = true := by decide +kernel
theorem identity_046 : precedentMemoryChunk 46 = true := by decide +kernel
theorem identity_047 : precedentMemoryChunk 47 = true := by decide +kernel
theorem identity_048 : precedentMemoryChunk 48 = true := by decide +kernel
theorem identity_049 : precedentMemoryChunk 49 = true := by decide +kernel
theorem identity_050 : precedentMemoryChunk 50 = true := by decide +kernel
theorem identity_051 : precedentMemoryChunk 51 = true := by decide +kernel
theorem identity_052 : precedentMemoryChunk 52 = true := by decide +kernel
theorem identity_053 : precedentMemoryChunk 53 = true := by decide +kernel
theorem identity_054 : precedentMemoryChunk 54 = true := by decide +kernel
theorem identity_055 : precedentMemoryChunk 55 = true := by decide +kernel
theorem identity_056 : precedentMemoryChunk 56 = true := by decide +kernel
theorem identity_057 : precedentMemoryChunk 57 = true := by decide +kernel
theorem identity_058 : precedentMemoryChunk 58 = true := by decide +kernel
theorem identity_059 : precedentMemoryChunk 59 = true := by decide +kernel
theorem identity_060 : precedentMemoryChunk 60 = true := by decide +kernel
theorem identity_061 : precedentMemoryChunk 61 = true := by decide +kernel
theorem identity_062 : precedentMemoryChunk 62 = true := by decide +kernel
theorem identity_063 : precedentMemoryChunk 63 = true := by decide +kernel
theorem identity_064 : precedentMemoryChunk 64 = true := by decide +kernel
theorem identity_065 : precedentMemoryChunk 65 = true := by decide +kernel
theorem identity_066 : precedentMemoryChunk 66 = true := by decide +kernel
theorem identity_067 : precedentMemoryChunk 67 = true := by decide +kernel
theorem identity_068 : precedentMemoryChunk 68 = true := by decide +kernel
theorem identity_069 : precedentMemoryChunk 69 = true := by decide +kernel
theorem identity_070 : precedentMemoryChunk 70 = true := by decide +kernel
theorem identity_071 : precedentMemoryChunk 71 = true := by decide +kernel
theorem identity_072 : precedentMemoryChunk 72 = true := by decide +kernel
theorem identity_073 : precedentMemoryChunk 73 = true := by decide +kernel
theorem identity_074 : precedentMemoryChunk 74 = true := by decide +kernel
theorem identity_075 : precedentMemoryChunk 75 = true := by decide +kernel
theorem identity_076 : precedentMemoryChunk 76 = true := by decide +kernel
theorem identity_077 : precedentMemoryChunk 77 = true := by decide +kernel
theorem identity_078 : precedentMemoryChunk 78 = true := by decide +kernel
theorem identity_079 : precedentMemoryChunk 79 = true := by decide +kernel
theorem identity_080 : precedentMemoryChunk 80 = true := by decide +kernel
theorem identity_081 : precedentMemoryChunk 81 = true := by decide +kernel
theorem identity_082 : precedentMemoryChunk 82 = true := by decide +kernel
theorem identity_083 : precedentMemoryChunk 83 = true := by decide +kernel
theorem identity_084 : precedentMemoryChunk 84 = true := by decide +kernel
theorem identity_085 : precedentMemoryChunk 85 = true := by decide +kernel
theorem identity_086 : precedentMemoryChunk 86 = true := by decide +kernel
theorem identity_087 : precedentMemoryChunk 87 = true := by decide +kernel
theorem identity_088 : precedentMemoryChunk 88 = true := by decide +kernel
theorem identity_089 : precedentMemoryChunk 89 = true := by decide +kernel
theorem identity_090 : precedentMemoryChunk 90 = true := by decide +kernel
theorem identity_091 : precedentMemoryChunk 91 = true := by decide +kernel
theorem identity_092 : precedentMemoryChunk 92 = true := by decide +kernel
theorem identity_093 : precedentMemoryChunk 93 = true := by decide +kernel
theorem identity_094 : precedentMemoryChunk 94 = true := by decide +kernel
theorem identity_095 : precedentMemoryChunk 95 = true := by decide +kernel
theorem identity_096 : precedentMemoryChunk 96 = true := by decide +kernel
theorem identity_097 : precedentMemoryChunk 97 = true := by decide +kernel
theorem identity_098 : precedentMemoryChunk 98 = true := by decide +kernel
theorem identity_099 : precedentMemoryChunk 99 = true := by decide +kernel
theorem identity_100 : precedentMemoryChunk 100 = true := by decide +kernel
theorem identity_101 : precedentMemoryChunk 101 = true := by decide +kernel
theorem identity_102 : precedentMemoryChunk 102 = true := by decide +kernel
theorem identity_103 : precedentMemoryChunk 103 = true := by decide +kernel
theorem identity_104 : precedentMemoryChunk 104 = true := by decide +kernel
theorem identity_105 : precedentMemoryChunk 105 = true := by decide +kernel
theorem identity_106 : precedentMemoryChunk 106 = true := by decide +kernel
theorem identity_107 : precedentMemoryChunk 107 = true := by decide +kernel
theorem identity_108 : precedentMemoryChunk 108 = true := by decide +kernel
theorem identity_109 : precedentMemoryChunk 109 = true := by decide +kernel
theorem identity_110 : precedentMemoryChunk 110 = true := by decide +kernel
theorem identity_111 : precedentMemoryChunk 111 = true := by decide +kernel
theorem identity_112 : precedentMemoryChunk 112 = true := by decide +kernel
theorem identity_113 : precedentMemoryChunk 113 = true := by decide +kernel
theorem identity_114 : precedentMemoryChunk 114 = true := by decide +kernel
theorem identity_115 : precedentMemoryChunk 115 = true := by decide +kernel
theorem identity_116 : precedentMemoryChunk 116 = true := by decide +kernel
theorem identity_117 : precedentMemoryChunk 117 = true := by decide +kernel
theorem identity_118 : precedentMemoryChunk 118 = true := by decide +kernel
theorem identity_119 : precedentMemoryChunk 119 = true := by decide +kernel
theorem identity_120 : precedentMemoryChunk 120 = true := by decide +kernel
theorem identity_121 : precedentMemoryChunk 121 = true := by decide +kernel
theorem identity_122 : precedentMemoryChunk 122 = true := by decide +kernel
theorem identity_123 : precedentMemoryChunk 123 = true := by decide +kernel
theorem identity_124 : precedentMemoryChunk 124 = true := by decide +kernel
theorem identity_125 : precedentMemoryChunk 125 = true := by decide +kernel
theorem identity_126 : precedentMemoryChunk 126 = true := by decide +kernel
theorem identity_127 : precedentMemoryChunk 127 = true := by decide +kernel
theorem identity_128 : precedentMemoryChunk 128 = true := by decide +kernel
theorem identity_129 : precedentMemoryChunk 129 = true := by decide +kernel
theorem identity_130 : precedentMemoryChunk 130 = true := by decide +kernel
theorem identity_131 : precedentMemoryChunk 131 = true := by decide +kernel
theorem identity_132 : precedentMemoryChunk 132 = true := by decide +kernel
theorem identity_133 : precedentMemoryChunk 133 = true := by decide +kernel
theorem identity_134 : precedentMemoryChunk 134 = true := by decide +kernel
theorem identity_135 : precedentMemoryChunk 135 = true := by decide +kernel
theorem identity_136 : precedentMemoryChunk 136 = true := by decide +kernel
theorem identity_137 : precedentMemoryChunk 137 = true := by decide +kernel
theorem identity_138 : precedentMemoryChunk 138 = true := by decide +kernel
theorem identity_139 : precedentMemoryChunk 139 = true := by decide +kernel
theorem identity_140 : precedentMemoryChunk 140 = true := by decide +kernel

theorem precedent_memory_checked : (Array.range 141).all precedentMemoryChunk = true := by
  apply Array.all_eq_true.mpr
  intro index bound
  have limit : index < 141 := by simpa only [Array.size_range] using bound
  simp only [Array.getElem_range]
  match index with
  | 0 => exact identity_000
  | 1 => exact identity_001
  | 2 => exact identity_002
  | 3 => exact identity_003
  | 4 => exact identity_004
  | 5 => exact identity_005
  | 6 => exact identity_006
  | 7 => exact identity_007
  | 8 => exact identity_008
  | 9 => exact identity_009
  | 10 => exact identity_010
  | 11 => exact identity_011
  | 12 => exact identity_012
  | 13 => exact identity_013
  | 14 => exact identity_014
  | 15 => exact identity_015
  | 16 => exact identity_016
  | 17 => exact identity_017
  | 18 => exact identity_018
  | 19 => exact identity_019
  | 20 => exact identity_020
  | 21 => exact identity_021
  | 22 => exact identity_022
  | 23 => exact identity_023
  | 24 => exact identity_024
  | 25 => exact identity_025
  | 26 => exact identity_026
  | 27 => exact identity_027
  | 28 => exact identity_028
  | 29 => exact identity_029
  | 30 => exact identity_030
  | 31 => exact identity_031
  | 32 => exact identity_032
  | 33 => exact identity_033
  | 34 => exact identity_034
  | 35 => exact identity_035
  | 36 => exact identity_036
  | 37 => exact identity_037
  | 38 => exact identity_038
  | 39 => exact identity_039
  | 40 => exact identity_040
  | 41 => exact identity_041
  | 42 => exact identity_042
  | 43 => exact identity_043
  | 44 => exact identity_044
  | 45 => exact identity_045
  | 46 => exact identity_046
  | 47 => exact identity_047
  | 48 => exact identity_048
  | 49 => exact identity_049
  | 50 => exact identity_050
  | 51 => exact identity_051
  | 52 => exact identity_052
  | 53 => exact identity_053
  | 54 => exact identity_054
  | 55 => exact identity_055
  | 56 => exact identity_056
  | 57 => exact identity_057
  | 58 => exact identity_058
  | 59 => exact identity_059
  | 60 => exact identity_060
  | 61 => exact identity_061
  | 62 => exact identity_062
  | 63 => exact identity_063
  | 64 => exact identity_064
  | 65 => exact identity_065
  | 66 => exact identity_066
  | 67 => exact identity_067
  | 68 => exact identity_068
  | 69 => exact identity_069
  | 70 => exact identity_070
  | 71 => exact identity_071
  | 72 => exact identity_072
  | 73 => exact identity_073
  | 74 => exact identity_074
  | 75 => exact identity_075
  | 76 => exact identity_076
  | 77 => exact identity_077
  | 78 => exact identity_078
  | 79 => exact identity_079
  | 80 => exact identity_080
  | 81 => exact identity_081
  | 82 => exact identity_082
  | 83 => exact identity_083
  | 84 => exact identity_084
  | 85 => exact identity_085
  | 86 => exact identity_086
  | 87 => exact identity_087
  | 88 => exact identity_088
  | 89 => exact identity_089
  | 90 => exact identity_090
  | 91 => exact identity_091
  | 92 => exact identity_092
  | 93 => exact identity_093
  | 94 => exact identity_094
  | 95 => exact identity_095
  | 96 => exact identity_096
  | 97 => exact identity_097
  | 98 => exact identity_098
  | 99 => exact identity_099
  | 100 => exact identity_100
  | 101 => exact identity_101
  | 102 => exact identity_102
  | 103 => exact identity_103
  | 104 => exact identity_104
  | 105 => exact identity_105
  | 106 => exact identity_106
  | 107 => exact identity_107
  | 108 => exact identity_108
  | 109 => exact identity_109
  | 110 => exact identity_110
  | 111 => exact identity_111
  | 112 => exact identity_112
  | 113 => exact identity_113
  | 114 => exact identity_114
  | 115 => exact identity_115
  | 116 => exact identity_116
  | 117 => exact identity_117
  | 118 => exact identity_118
  | 119 => exact identity_119
  | 120 => exact identity_120
  | 121 => exact identity_121
  | 122 => exact identity_122
  | 123 => exact identity_123
  | 124 => exact identity_124
  | 125 => exact identity_125
  | 126 => exact identity_126
  | 127 => exact identity_127
  | 128 => exact identity_128
  | 129 => exact identity_129
  | 130 => exact identity_130
  | 131 => exact identity_131
  | 132 => exact identity_132
  | 133 => exact identity_133
  | 134 => exact identity_134
  | 135 => exact identity_135
  | 136 => exact identity_136
  | 137 => exact identity_137
  | 138 => exact identity_138
  | 139 => exact identity_139
  | 140 => exact identity_140
  | rest+141 => omega

theorem precedent_memory_identity (index : Nat) (bound : index < 8985)
    (kept : SClean.Position.kept index = true) (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (target : SClean.Position.target (SClean.Position.point index) = .memory load size rt rn mode) :
    SClean.Position.source index = .memory load size rt rn mode := by
  have blockBound : index/64 < 141 := by omega
  have all := Array.all_eq_true.mp precedent_memory_checked (index/64) (by simpa using blockBound)
  rw [Array.getElem_range] at all
  have offsetBound : index%64 < min 64 (8985-64*(index/64)) := by omega
  have checked := Array.all_eq_true.mp all (index%64) (by simpa using offsetBound)
  rw [Array.getElem_range] at checked
  have restore : 64*(index/64)+index%64 = index := by omega
  simp only [restore,precedentMemoryIdentity,kept,↓reduceIte,target,decide_eq_true_eq] at checked
  exact checked

end STune.Split.Memory
