import SPromote.AbstractFacts

-- @ref LLP 0002.003#118-s4-the-route — collect bounded initialized-read and CFG-flow checks.
namespace SPromote.AbstractChecks
open AbstractFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem all_blocks_checked : (Array.range Static.blocks.size).all Abstract.blockCheck = true := by
  apply Array.all_eq_true.mpr
  intro index bound
  have limit : index < 141 := by simpa only [Array.size_range,source_block_count] using bound
  simp only [Array.getElem_range]
  match index with
  | 0 => exact block000
  | 1 => exact block001
  | 2 => exact block002
  | 3 => exact block003
  | 4 => exact block004
  | 5 => exact block005
  | 6 => exact block006
  | 7 => exact block007
  | 8 => exact block008
  | 9 => exact block009
  | 10 => exact block010
  | 11 => exact block011
  | 12 => exact block012
  | 13 => exact block013
  | 14 => exact block014
  | 15 => exact block015
  | 16 => exact block016
  | 17 => exact block017
  | 18 => exact block018
  | 19 => exact block019
  | 20 => exact block020
  | 21 => exact block021
  | 22 => exact block022
  | 23 => exact block023
  | 24 => exact block024
  | 25 => exact block025
  | 26 => exact block026
  | 27 => exact block027
  | 28 => exact block028
  | 29 => exact block029
  | 30 => exact block030
  | 31 => exact block031
  | 32 => exact block032
  | 33 => exact block033
  | 34 => exact block034
  | 35 => exact block035
  | 36 => exact block036
  | 37 => exact block037
  | 38 => exact block038
  | 39 => exact block039
  | 40 => exact block040
  | 41 => exact block041
  | 42 => exact block042
  | 43 => exact block043
  | 44 => exact block044
  | 45 => exact block045
  | 46 => exact block046
  | 47 => exact block047
  | 48 => exact block048
  | 49 => exact block049
  | 50 => exact block050
  | 51 => exact block051
  | 52 => exact block052
  | 53 => exact block053
  | 54 => exact block054
  | 55 => exact block055
  | 56 => exact block056
  | 57 => exact block057
  | 58 => exact block058
  | 59 => exact block059
  | 60 => exact block060
  | 61 => exact block061
  | 62 => exact block062
  | 63 => exact block063
  | 64 => exact block064
  | 65 => exact block065
  | 66 => exact block066
  | 67 => exact block067
  | 68 => exact block068
  | 69 => exact block069
  | 70 => exact block070
  | 71 => exact block071
  | 72 => exact block072
  | 73 => exact block073
  | 74 => exact block074
  | 75 => exact block075
  | 76 => exact block076
  | 77 => exact block077
  | 78 => exact block078
  | 79 => exact block079
  | 80 => exact block080
  | 81 => exact block081
  | 82 => exact block082
  | 83 => exact block083
  | 84 => exact block084
  | 85 => exact block085
  | 86 => exact block086
  | 87 => exact block087
  | 88 => exact block088
  | 89 => exact block089
  | 90 => exact block090
  | 91 => exact block091
  | 92 => exact block092
  | 93 => exact block093
  | 94 => exact block094
  | 95 => exact block095
  | 96 => exact block096
  | 97 => exact block097
  | 98 => exact block098
  | 99 => exact block099
  | 100 => exact block100
  | 101 => exact block101
  | 102 => exact block102
  | 103 => exact block103
  | 104 => exact block104
  | 105 => exact block105
  | 106 => exact block106
  | 107 => exact block107
  | 108 => exact block108
  | 109 => exact block109
  | 110 => exact block110
  | 111 => exact block111
  | 112 => exact block112
  | 113 => exact block113
  | 114 => exact block114
  | 115 => exact block115
  | 116 => exact block116
  | 117 => exact block117
  | 118 => exact block118
  | 119 => exact block119
  | 120 => exact block120
  | 121 => exact block121
  | 122 => exact block122
  | 123 => exact block123
  | 124 => exact block124
  | 125 => exact block125
  | 126 => exact block126
  | 127 => exact block127
  | 128 => exact block128
  | 129 => exact block129
  | 130 => exact block130
  | 131 => exact block131
  | 132 => exact block132
  | 133 => exact block133
  | 134 => exact block134
  | 135 => exact block135
  | 136 => exact block136
  | 137 => exact block137
  | 138 => exact block138
  | 139 => exact block139
  | 140 => exact block140
  | rest+141 => omega

#print axioms all_blocks_checked
end SPromote.AbstractChecks
