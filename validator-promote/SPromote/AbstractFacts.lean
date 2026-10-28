import SPromote.Abstract

-- @ref LLP 0002.003#118-s4-the-route — bounded kernel checks of definedness and constant-flow proposals.
namespace SPromote.AbstractFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem source_block_count : Static.blocks.size = 141 := by decide +kernel
theorem fact_block_count : Abstract.factBlocks.size = 141 := by decide +kernel
theorem entries_checked : Abstract.entryCheck = true := by decide +kernel
theorem calls_checked : Abstract.callEntryCheck = true := by decide +kernel

theorem block000 : Abstract.blockCheck 0 = true := by decide +kernel
theorem block001 : Abstract.blockCheck 1 = true := by decide +kernel
theorem block002 : Abstract.blockCheck 2 = true := by decide +kernel
theorem block003 : Abstract.blockCheck 3 = true := by decide +kernel
theorem block004 : Abstract.blockCheck 4 = true := by decide +kernel
theorem block005 : Abstract.blockCheck 5 = true := by decide +kernel
theorem block006 : Abstract.blockCheck 6 = true := by decide +kernel
theorem block007 : Abstract.blockCheck 7 = true := by decide +kernel
theorem block008 : Abstract.blockCheck 8 = true := by decide +kernel
theorem block009 : Abstract.blockCheck 9 = true := by decide +kernel
theorem block010 : Abstract.blockCheck 10 = true := by decide +kernel
theorem block011 : Abstract.blockCheck 11 = true := by decide +kernel
theorem block012 : Abstract.blockCheck 12 = true := by decide +kernel
theorem block013 : Abstract.blockCheck 13 = true := by decide +kernel
theorem block014 : Abstract.blockCheck 14 = true := by decide +kernel
theorem block015 : Abstract.blockCheck 15 = true := by decide +kernel
theorem block016 : Abstract.blockCheck 16 = true := by decide +kernel
theorem block017 : Abstract.blockCheck 17 = true := by decide +kernel
theorem block018 : Abstract.blockCheck 18 = true := by decide +kernel
theorem block019 : Abstract.blockCheck 19 = true := by decide +kernel
theorem block020 : Abstract.blockCheck 20 = true := by decide +kernel
theorem block021 : Abstract.blockCheck 21 = true := by decide +kernel
theorem block022 : Abstract.blockCheck 22 = true := by decide +kernel
theorem block023 : Abstract.blockCheck 23 = true := by decide +kernel
theorem block024 : Abstract.blockCheck 24 = true := by decide +kernel
theorem block025 : Abstract.blockCheck 25 = true := by decide +kernel
theorem block026 : Abstract.blockCheck 26 = true := by decide +kernel
theorem block027 : Abstract.blockCheck 27 = true := by decide +kernel
theorem block028 : Abstract.blockCheck 28 = true := by decide +kernel
theorem block029 : Abstract.blockCheck 29 = true := by decide +kernel
theorem block030 : Abstract.blockCheck 30 = true := by decide +kernel
theorem block031 : Abstract.blockCheck 31 = true := by decide +kernel
theorem block032 : Abstract.blockCheck 32 = true := by decide +kernel
theorem block033 : Abstract.blockCheck 33 = true := by decide +kernel
theorem block034 : Abstract.blockCheck 34 = true := by decide +kernel
theorem block035 : Abstract.blockCheck 35 = true := by decide +kernel
theorem block036 : Abstract.blockCheck 36 = true := by decide +kernel
theorem block037 : Abstract.blockCheck 37 = true := by decide +kernel
theorem block038 : Abstract.blockCheck 38 = true := by decide +kernel
theorem block039 : Abstract.blockCheck 39 = true := by decide +kernel
theorem block040 : Abstract.blockCheck 40 = true := by decide +kernel
theorem block041 : Abstract.blockCheck 41 = true := by decide +kernel
theorem block042 : Abstract.blockCheck 42 = true := by decide +kernel
theorem block043 : Abstract.blockCheck 43 = true := by decide +kernel
theorem block044 : Abstract.blockCheck 44 = true := by decide +kernel
theorem block045 : Abstract.blockCheck 45 = true := by decide +kernel
theorem block046 : Abstract.blockCheck 46 = true := by decide +kernel
theorem block047 : Abstract.blockCheck 47 = true := by decide +kernel
theorem block048 : Abstract.blockCheck 48 = true := by decide +kernel
theorem block049 : Abstract.blockCheck 49 = true := by decide +kernel
theorem block050 : Abstract.blockCheck 50 = true := by decide +kernel
theorem block051 : Abstract.blockCheck 51 = true := by decide +kernel
theorem block052 : Abstract.blockCheck 52 = true := by decide +kernel
theorem block053 : Abstract.blockCheck 53 = true := by decide +kernel
theorem block054 : Abstract.blockCheck 54 = true := by decide +kernel
theorem block055 : Abstract.blockCheck 55 = true := by decide +kernel
theorem block056 : Abstract.blockCheck 56 = true := by decide +kernel
theorem block057 : Abstract.blockCheck 57 = true := by decide +kernel
theorem block058 : Abstract.blockCheck 58 = true := by decide +kernel
theorem block059 : Abstract.blockCheck 59 = true := by decide +kernel
theorem block060 : Abstract.blockCheck 60 = true := by decide +kernel
theorem block061 : Abstract.blockCheck 61 = true := by decide +kernel
theorem block062 : Abstract.blockCheck 62 = true := by decide +kernel
theorem block063 : Abstract.blockCheck 63 = true := by decide +kernel
theorem block064 : Abstract.blockCheck 64 = true := by decide +kernel
theorem block065 : Abstract.blockCheck 65 = true := by decide +kernel
theorem block066 : Abstract.blockCheck 66 = true := by decide +kernel
theorem block067 : Abstract.blockCheck 67 = true := by decide +kernel
theorem block068 : Abstract.blockCheck 68 = true := by decide +kernel
theorem block069 : Abstract.blockCheck 69 = true := by decide +kernel
theorem block070 : Abstract.blockCheck 70 = true := by decide +kernel
theorem block071 : Abstract.blockCheck 71 = true := by decide +kernel
theorem block072 : Abstract.blockCheck 72 = true := by decide +kernel
theorem block073 : Abstract.blockCheck 73 = true := by decide +kernel
theorem block074 : Abstract.blockCheck 74 = true := by decide +kernel
theorem block075 : Abstract.blockCheck 75 = true := by decide +kernel
theorem block076 : Abstract.blockCheck 76 = true := by decide +kernel
theorem block077 : Abstract.blockCheck 77 = true := by decide +kernel
theorem block078 : Abstract.blockCheck 78 = true := by decide +kernel
theorem block079 : Abstract.blockCheck 79 = true := by decide +kernel
theorem block080 : Abstract.blockCheck 80 = true := by decide +kernel
theorem block081 : Abstract.blockCheck 81 = true := by decide +kernel
theorem block082 : Abstract.blockCheck 82 = true := by decide +kernel
theorem block083 : Abstract.blockCheck 83 = true := by decide +kernel
theorem block084 : Abstract.blockCheck 84 = true := by decide +kernel
theorem block085 : Abstract.blockCheck 85 = true := by decide +kernel
theorem block086 : Abstract.blockCheck 86 = true := by decide +kernel
theorem block087 : Abstract.blockCheck 87 = true := by decide +kernel
theorem block088 : Abstract.blockCheck 88 = true := by decide +kernel
theorem block089 : Abstract.blockCheck 89 = true := by decide +kernel
theorem block090 : Abstract.blockCheck 90 = true := by decide +kernel
theorem block091 : Abstract.blockCheck 91 = true := by decide +kernel
theorem block092 : Abstract.blockCheck 92 = true := by decide +kernel
theorem block093 : Abstract.blockCheck 93 = true := by decide +kernel
theorem block094 : Abstract.blockCheck 94 = true := by decide +kernel
theorem block095 : Abstract.blockCheck 95 = true := by decide +kernel
theorem block096 : Abstract.blockCheck 96 = true := by decide +kernel
theorem block097 : Abstract.blockCheck 97 = true := by decide +kernel
theorem block098 : Abstract.blockCheck 98 = true := by decide +kernel
theorem block099 : Abstract.blockCheck 99 = true := by decide +kernel
theorem block100 : Abstract.blockCheck 100 = true := by decide +kernel
theorem block101 : Abstract.blockCheck 101 = true := by decide +kernel
theorem block102 : Abstract.blockCheck 102 = true := by decide +kernel
theorem block103 : Abstract.blockCheck 103 = true := by decide +kernel
theorem block104 : Abstract.blockCheck 104 = true := by decide +kernel
theorem block105 : Abstract.blockCheck 105 = true := by decide +kernel
theorem block106 : Abstract.blockCheck 106 = true := by decide +kernel
theorem block107 : Abstract.blockCheck 107 = true := by decide +kernel
theorem block108 : Abstract.blockCheck 108 = true := by decide +kernel
theorem block109 : Abstract.blockCheck 109 = true := by decide +kernel
theorem block110 : Abstract.blockCheck 110 = true := by decide +kernel
theorem block111 : Abstract.blockCheck 111 = true := by decide +kernel
theorem block112 : Abstract.blockCheck 112 = true := by decide +kernel
theorem block113 : Abstract.blockCheck 113 = true := by decide +kernel
theorem block114 : Abstract.blockCheck 114 = true := by decide +kernel
theorem block115 : Abstract.blockCheck 115 = true := by decide +kernel
theorem block116 : Abstract.blockCheck 116 = true := by decide +kernel
theorem block117 : Abstract.blockCheck 117 = true := by decide +kernel
theorem block118 : Abstract.blockCheck 118 = true := by decide +kernel
theorem block119 : Abstract.blockCheck 119 = true := by decide +kernel
theorem block120 : Abstract.blockCheck 120 = true := by decide +kernel
theorem block121 : Abstract.blockCheck 121 = true := by decide +kernel
theorem block122 : Abstract.blockCheck 122 = true := by decide +kernel
theorem block123 : Abstract.blockCheck 123 = true := by decide +kernel
theorem block124 : Abstract.blockCheck 124 = true := by decide +kernel
theorem block125 : Abstract.blockCheck 125 = true := by decide +kernel
theorem block126 : Abstract.blockCheck 126 = true := by decide +kernel
theorem block127 : Abstract.blockCheck 127 = true := by decide +kernel
theorem block128 : Abstract.blockCheck 128 = true := by decide +kernel
theorem block129 : Abstract.blockCheck 129 = true := by decide +kernel
theorem block130 : Abstract.blockCheck 130 = true := by decide +kernel
theorem block131 : Abstract.blockCheck 131 = true := by decide +kernel
theorem block132 : Abstract.blockCheck 132 = true := by decide +kernel
theorem block133 : Abstract.blockCheck 133 = true := by decide +kernel
theorem block134 : Abstract.blockCheck 134 = true := by decide +kernel
theorem block135 : Abstract.blockCheck 135 = true := by decide +kernel
theorem block136 : Abstract.blockCheck 136 = true := by decide +kernel
theorem block137 : Abstract.blockCheck 137 = true := by decide +kernel
theorem block138 : Abstract.blockCheck 138 = true := by decide +kernel
theorem block139 : Abstract.blockCheck 139 = true := by decide +kernel
theorem block140 : Abstract.blockCheck 140 = true := by decide +kernel

end SPromote.AbstractFacts
