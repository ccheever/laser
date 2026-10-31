import SDscan.Split.HelperIdent.ScopeChecks.G17

-- @ref LLP 0002.003#34-producers — expose the complete bounded memory-form certificate.
namespace SDscan.Split.HelperIdent.FrameScope
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem clean_checked (chunk : Nat) (bound : chunk < 141) : cleanCheck chunk = true := by
  match chunk with
  | 0 => exact clean_chunk000
  | 1 => exact clean_chunk001
  | 2 => exact clean_chunk002
  | 3 => exact clean_chunk003
  | 4 => exact clean_chunk004
  | 5 => exact clean_chunk005
  | 6 => exact clean_chunk006
  | 7 => exact clean_chunk007
  | 8 => exact clean_chunk008
  | 9 => exact clean_chunk009
  | 10 => exact clean_chunk010
  | 11 => exact clean_chunk011
  | 12 => exact clean_chunk012
  | 13 => exact clean_chunk013
  | 14 => exact clean_chunk014
  | 15 => exact clean_chunk015
  | 16 => exact clean_chunk016
  | 17 => exact clean_chunk017
  | 18 => exact clean_chunk018
  | 19 => exact clean_chunk019
  | 20 => exact clean_chunk020
  | 21 => exact clean_chunk021
  | 22 => exact clean_chunk022
  | 23 => exact clean_chunk023
  | 24 => exact clean_chunk024
  | 25 => exact clean_chunk025
  | 26 => exact clean_chunk026
  | 27 => exact clean_chunk027
  | 28 => exact clean_chunk028
  | 29 => exact clean_chunk029
  | 30 => exact clean_chunk030
  | 31 => exact clean_chunk031
  | 32 => exact clean_chunk032
  | 33 => exact clean_chunk033
  | 34 => exact clean_chunk034
  | 35 => exact clean_chunk035
  | 36 => exact clean_chunk036
  | 37 => exact clean_chunk037
  | 38 => exact clean_chunk038
  | 39 => exact clean_chunk039
  | 40 => exact clean_chunk040
  | 41 => exact clean_chunk041
  | 42 => exact clean_chunk042
  | 43 => exact clean_chunk043
  | 44 => exact clean_chunk044
  | 45 => exact clean_chunk045
  | 46 => exact clean_chunk046
  | 47 => exact clean_chunk047
  | 48 => exact clean_chunk048
  | 49 => exact clean_chunk049
  | 50 => exact clean_chunk050
  | 51 => exact clean_chunk051
  | 52 => exact clean_chunk052
  | 53 => exact clean_chunk053
  | 54 => exact clean_chunk054
  | 55 => exact clean_chunk055
  | 56 => exact clean_chunk056
  | 57 => exact clean_chunk057
  | 58 => exact clean_chunk058
  | 59 => exact clean_chunk059
  | 60 => exact clean_chunk060
  | 61 => exact clean_chunk061
  | 62 => exact clean_chunk062
  | 63 => exact clean_chunk063
  | 64 => exact clean_chunk064
  | 65 => exact clean_chunk065
  | 66 => exact clean_chunk066
  | 67 => exact clean_chunk067
  | 68 => exact clean_chunk068
  | 69 => exact clean_chunk069
  | 70 => exact clean_chunk070
  | 71 => exact clean_chunk071
  | 72 => exact clean_chunk072
  | 73 => exact clean_chunk073
  | 74 => exact clean_chunk074
  | 75 => exact clean_chunk075
  | 76 => exact clean_chunk076
  | 77 => exact clean_chunk077
  | 78 => exact clean_chunk078
  | 79 => exact clean_chunk079
  | 80 => exact clean_chunk080
  | 81 => exact clean_chunk081
  | 82 => exact clean_chunk082
  | 83 => exact clean_chunk083
  | 84 => exact clean_chunk084
  | 85 => exact clean_chunk085
  | 86 => exact clean_chunk086
  | 87 => exact clean_chunk087
  | 88 => exact clean_chunk088
  | 89 => exact clean_chunk089
  | 90 => exact clean_chunk090
  | 91 => exact clean_chunk091
  | 92 => exact clean_chunk092
  | 93 => exact clean_chunk093
  | 94 => exact clean_chunk094
  | 95 => exact clean_chunk095
  | 96 => exact clean_chunk096
  | 97 => exact clean_chunk097
  | 98 => exact clean_chunk098
  | 99 => exact clean_chunk099
  | 100 => exact clean_chunk100
  | 101 => exact clean_chunk101
  | 102 => exact clean_chunk102
  | 103 => exact clean_chunk103
  | 104 => exact clean_chunk104
  | 105 => exact clean_chunk105
  | 106 => exact clean_chunk106
  | 107 => exact clean_chunk107
  | 108 => exact clean_chunk108
  | 109 => exact clean_chunk109
  | 110 => exact clean_chunk110
  | 111 => exact clean_chunk111
  | 112 => exact clean_chunk112
  | 113 => exact clean_chunk113
  | 114 => exact clean_chunk114
  | 115 => exact clean_chunk115
  | 116 => exact clean_chunk116
  | 117 => exact clean_chunk117
  | 118 => exact clean_chunk118
  | 119 => exact clean_chunk119
  | 120 => exact clean_chunk120
  | 121 => exact clean_chunk121
  | 122 => exact clean_chunk122
  | 123 => exact clean_chunk123
  | 124 => exact clean_chunk124
  | 125 => exact clean_chunk125
  | 126 => exact clean_chunk126
  | 127 => exact clean_chunk127
  | 128 => exact clean_chunk128
  | 129 => exact clean_chunk129
  | 130 => exact clean_chunk130
  | 131 => exact clean_chunk131
  | 132 => exact clean_chunk132
  | 133 => exact clean_chunk133
  | 134 => exact clean_chunk134
  | 135 => exact clean_chunk135
  | 136 => exact clean_chunk136
  | 137 => exact clean_chunk137
  | 138 => exact clean_chunk138
  | 139 => exact clean_chunk139
  | 140 => exact clean_chunk140
  | n+141 => omega

theorem clean_shape (index : Nat) (bound : index < 8985) (kept : SClean.Position.kept index = true) :
    sameMemoryShape (SClean.Position.source index) (SClean.Position.target (SClean.Position.point index)) = true := by
  have checked := List.all_eq_true.mp (clean_checked (index/64) (by omega)) (index%64)
    (List.mem_range.mpr (by omega))
  have equal : 64*(index/64)+index%64 = index := by omega
  simpa only [equal,kept,Bool.not_true,Bool.false_or] using checked

#print axioms clean_shape
end SDscan.Split.HelperIdent.FrameScope

