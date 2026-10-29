import STune.Split.Memory.FiniteG00
import STune.Split.Memory.FiniteG01
import STune.Split.Memory.FiniteG02
import STune.Split.Memory.FiniteG03
import STune.Split.Memory.FiniteG04
import STune.Split.Memory.FiniteG05
import STune.Split.Memory.FiniteG06
import STune.Split.Memory.FiniteG07
import STune.Split.Memory.FiniteG08
import STune.Split.Memory.FiniteG09
import STune.Split.Memory.FiniteG10
import STune.Split.Memory.FiniteG11
import STune.Split.Memory.FiniteG12
import STune.Split.Memory.FiniteG13
import STune.Split.Memory.FiniteG14
import STune.Split.Memory.FiniteG15

-- @ref LLP 0002.003#34-producers — total lookup of the independently kernel-checked memory recipes.
namespace STune.Split.Memory.Metadata
open Validator Showcase.FragmentV1 Lower.FragmentV1 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Certificate.proposal

theorem chunk_checked (number : Nat) (bound : number < 241) : chunk number = true := by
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
  | 95 => exact chunk_095
  | 96 => exact chunk_096
  | 97 => exact chunk_097
  | 98 => exact chunk_098
  | 99 => exact chunk_099
  | 100 => exact chunk_100
  | 101 => exact chunk_101
  | 102 => exact chunk_102
  | 103 => exact chunk_103
  | 104 => exact chunk_104
  | 105 => exact chunk_105
  | 106 => exact chunk_106
  | 107 => exact chunk_107
  | 108 => exact chunk_108
  | 109 => exact chunk_109
  | 110 => exact chunk_110
  | 111 => exact chunk_111
  | 112 => exact chunk_112
  | 113 => exact chunk_113
  | 114 => exact chunk_114
  | 115 => exact chunk_115
  | 116 => exact chunk_116
  | 117 => exact chunk_117
  | 118 => exact chunk_118
  | 119 => exact chunk_119
  | 120 => exact chunk_120
  | 121 => exact chunk_121
  | 122 => exact chunk_122
  | 123 => exact chunk_123
  | 124 => exact chunk_124
  | 125 => exact chunk_125
  | 126 => exact chunk_126
  | 127 => exact chunk_127
  | 128 => exact chunk_128
  | 129 => exact chunk_129
  | 130 => exact chunk_130
  | 131 => exact chunk_131
  | 132 => exact chunk_132
  | 133 => exact chunk_133
  | 134 => exact chunk_134
  | 135 => exact chunk_135
  | 136 => exact chunk_136
  | 137 => exact chunk_137
  | 138 => exact chunk_138
  | 139 => exact chunk_139
  | 140 => exact chunk_140
  | 141 => exact chunk_141
  | 142 => exact chunk_142
  | 143 => exact chunk_143
  | 144 => exact chunk_144
  | 145 => exact chunk_145
  | 146 => exact chunk_146
  | 147 => exact chunk_147
  | 148 => exact chunk_148
  | 149 => exact chunk_149
  | 150 => exact chunk_150
  | 151 => exact chunk_151
  | 152 => exact chunk_152
  | 153 => exact chunk_153
  | 154 => exact chunk_154
  | 155 => exact chunk_155
  | 156 => exact chunk_156
  | 157 => exact chunk_157
  | 158 => exact chunk_158
  | 159 => exact chunk_159
  | 160 => exact chunk_160
  | 161 => exact chunk_161
  | 162 => exact chunk_162
  | 163 => exact chunk_163
  | 164 => exact chunk_164
  | 165 => exact chunk_165
  | 166 => exact chunk_166
  | 167 => exact chunk_167
  | 168 => exact chunk_168
  | 169 => exact chunk_169
  | 170 => exact chunk_170
  | 171 => exact chunk_171
  | 172 => exact chunk_172
  | 173 => exact chunk_173
  | 174 => exact chunk_174
  | 175 => exact chunk_175
  | 176 => exact chunk_176
  | 177 => exact chunk_177
  | 178 => exact chunk_178
  | 179 => exact chunk_179
  | 180 => exact chunk_180
  | 181 => exact chunk_181
  | 182 => exact chunk_182
  | 183 => exact chunk_183
  | 184 => exact chunk_184
  | 185 => exact chunk_185
  | 186 => exact chunk_186
  | 187 => exact chunk_187
  | 188 => exact chunk_188
  | 189 => exact chunk_189
  | 190 => exact chunk_190
  | 191 => exact chunk_191
  | 192 => exact chunk_192
  | 193 => exact chunk_193
  | 194 => exact chunk_194
  | 195 => exact chunk_195
  | 196 => exact chunk_196
  | 197 => exact chunk_197
  | 198 => exact chunk_198
  | 199 => exact chunk_199
  | 200 => exact chunk_200
  | 201 => exact chunk_201
  | 202 => exact chunk_202
  | 203 => exact chunk_203
  | 204 => exact chunk_204
  | 205 => exact chunk_205
  | 206 => exact chunk_206
  | 207 => exact chunk_207
  | 208 => exact chunk_208
  | 209 => exact chunk_209
  | 210 => exact chunk_210
  | 211 => exact chunk_211
  | 212 => exact chunk_212
  | 213 => exact chunk_213
  | 214 => exact chunk_214
  | 215 => exact chunk_215
  | 216 => exact chunk_216
  | 217 => exact chunk_217
  | 218 => exact chunk_218
  | 219 => exact chunk_219
  | 220 => exact chunk_220
  | 221 => exact chunk_221
  | 222 => exact chunk_222
  | 223 => exact chunk_223
  | 224 => exact chunk_224
  | 225 => exact chunk_225
  | 226 => exact chunk_226
  | 227 => exact chunk_227
  | 228 => exact chunk_228
  | 229 => exact chunk_229
  | 230 => exact chunk_230
  | 231 => exact chunk_231
  | 232 => exact chunk_232
  | 233 => exact chunk_233
  | 234 => exact chunk_234
  | 235 => exact chunk_235
  | 236 => exact chunk_236
  | 237 => exact chunk_237
  | 238 => exact chunk_238
  | 239 => exact chunk_239
  | 240 => exact chunk_240
  | rest+241 => omega

theorem checked (number : Nat) (bound : number < 964) :
    check (Certificate.proposal.blocks[number]?.getD default) = true := by
  have chunkBound : number/4 < 241 := by omega
  have all := Array.all_eq_true.mp (chunk_checked (number/4) chunkBound) (number%4)
    (by simp only [Array.size_range]; omega)
  rw [Array.getElem_range] at all
  have restore : 4*(number/4)+number%4 = number := by omega
  simpa only [restore] using all

#print axioms checked
end STune.Split.Memory.Metadata
