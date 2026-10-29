import STune.Split.Values.SourceChecks.G00
import STune.Split.Values.SourceChecks.G01
import STune.Split.Values.SourceChecks.G02
import STune.Split.Values.SourceChecks.G03

-- @ref LLP 0002.003#34-producers — expose source footprints for every actual clean instruction.
namespace STune.Split.Values.SourceFacts
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] SClean.Position.source SClean.Position.target SClean.Position.point SClean.Position.kept

theorem chunks : (Array.range 141).all chunk = true := by
  apply Array.all_eq_true.mpr
  intro index bound
  have limit : index < 141 := by simpa only [Array.size_range] using bound
  simp only [Array.getElem_range]
  match index with
  | 0 => exact chunk000
  | 1 => exact chunk001
  | 2 => exact chunk002
  | 3 => exact chunk003
  | 4 => exact chunk004
  | 5 => exact chunk005
  | 6 => exact chunk006
  | 7 => exact chunk007
  | 8 => exact chunk008
  | 9 => exact chunk009
  | 10 => exact chunk010
  | 11 => exact chunk011
  | 12 => exact chunk012
  | 13 => exact chunk013
  | 14 => exact chunk014
  | 15 => exact chunk015
  | 16 => exact chunk016
  | 17 => exact chunk017
  | 18 => exact chunk018
  | 19 => exact chunk019
  | 20 => exact chunk020
  | 21 => exact chunk021
  | 22 => exact chunk022
  | 23 => exact chunk023
  | 24 => exact chunk024
  | 25 => exact chunk025
  | 26 => exact chunk026
  | 27 => exact chunk027
  | 28 => exact chunk028
  | 29 => exact chunk029
  | 30 => exact chunk030
  | 31 => exact chunk031
  | 32 => exact chunk032
  | 33 => exact chunk033
  | 34 => exact chunk034
  | 35 => exact chunk035
  | 36 => exact chunk036
  | 37 => exact chunk037
  | 38 => exact chunk038
  | 39 => exact chunk039
  | 40 => exact chunk040
  | 41 => exact chunk041
  | 42 => exact chunk042
  | 43 => exact chunk043
  | 44 => exact chunk044
  | 45 => exact chunk045
  | 46 => exact chunk046
  | 47 => exact chunk047
  | 48 => exact chunk048
  | 49 => exact chunk049
  | 50 => exact chunk050
  | 51 => exact chunk051
  | 52 => exact chunk052
  | 53 => exact chunk053
  | 54 => exact chunk054
  | 55 => exact chunk055
  | 56 => exact chunk056
  | 57 => exact chunk057
  | 58 => exact chunk058
  | 59 => exact chunk059
  | 60 => exact chunk060
  | 61 => exact chunk061
  | 62 => exact chunk062
  | 63 => exact chunk063
  | 64 => exact chunk064
  | 65 => exact chunk065
  | 66 => exact chunk066
  | 67 => exact chunk067
  | 68 => exact chunk068
  | 69 => exact chunk069
  | 70 => exact chunk070
  | 71 => exact chunk071
  | 72 => exact chunk072
  | 73 => exact chunk073
  | 74 => exact chunk074
  | 75 => exact chunk075
  | 76 => exact chunk076
  | 77 => exact chunk077
  | 78 => exact chunk078
  | 79 => exact chunk079
  | 80 => exact chunk080
  | 81 => exact chunk081
  | 82 => exact chunk082
  | 83 => exact chunk083
  | 84 => exact chunk084
  | 85 => exact chunk085
  | 86 => exact chunk086
  | 87 => exact chunk087
  | 88 => exact chunk088
  | 89 => exact chunk089
  | 90 => exact chunk090
  | 91 => exact chunk091
  | 92 => exact chunk092
  | 93 => exact chunk093
  | 94 => exact chunk094
  | 95 => exact chunk095
  | 96 => exact chunk096
  | 97 => exact chunk097
  | 98 => exact chunk098
  | 99 => exact chunk099
  | 100 => exact chunk100
  | 101 => exact chunk101
  | 102 => exact chunk102
  | 103 => exact chunk103
  | 104 => exact chunk104
  | 105 => exact chunk105
  | 106 => exact chunk106
  | 107 => exact chunk107
  | 108 => exact chunk108
  | 109 => exact chunk109
  | 110 => exact chunk110
  | 111 => exact chunk111
  | 112 => exact chunk112
  | 113 => exact chunk113
  | 114 => exact chunk114
  | 115 => exact chunk115
  | 116 => exact chunk116
  | 117 => exact chunk117
  | 118 => exact chunk118
  | 119 => exact chunk119
  | 120 => exact chunk120
  | 121 => exact chunk121
  | 122 => exact chunk122
  | 123 => exact chunk123
  | 124 => exact chunk124
  | 125 => exact chunk125
  | 126 => exact chunk126
  | 127 => exact chunk127
  | 128 => exact chunk128
  | 129 => exact chunk129
  | 130 => exact chunk130
  | 131 => exact chunk131
  | 132 => exact chunk132
  | 133 => exact chunk133
  | 134 => exact chunk134
  | 135 => exact chunk135
  | 136 => exact chunk136
  | 137 => exact chunk137
  | 138 => exact chunk138
  | 139 => exact chunk139
  | 140 => exact chunk140
  | rest+141 => omega

theorem checked (index : Nat) (bound : index < 8985) : shape index = true := by
  have chunkBound : index/64 < 141 := by omega
  have all := Array.all_eq_true.mp chunks (index/64) (by simpa using chunkBound)
  rw [Array.getElem_range] at all
  have offsetBound : index%64 < min 64 (8985-64*(index/64)) := by omega
  have found := Array.all_eq_true.mp all (index%64) (by simpa using offsetBound)
  rw [Array.getElem_range] at found
  have restore : 64*(index/64)+index%64 = index := by omega
  simpa only [restore] using found

#print axioms checked
end STune.Split.Values.SourceFacts
