import SPromote.TargetCheck

-- @ref LLP 0002.003#118-s4-the-route — bounded kernel checks of the exact promotion certificate.
namespace SPromote.RewriteFacts
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem block_count : Static.blocks.size = 141 := by decide +kernel
theorem calls_checked : TargetCheck.callsWellFormed = true := by decide +kernel
theorem colors_checked : TargetCheck.colorsAllowed = true := by decide +kernel
theorem resumes_checked : TargetCheck.resumes = true := by decide +kernel
theorem initial_point : Target.point 0 = 0 := by decide +kernel
theorem final_point : Target.point 8967 = 8985 := by decide +kernel

theorem block000 : TargetCheck.blockCheck 0 = true := by decide +kernel
theorem block001 : TargetCheck.blockCheck 1 = true := by decide +kernel
theorem block002 : TargetCheck.blockCheck 2 = true := by decide +kernel
theorem block003 : TargetCheck.blockCheck 3 = true := by decide +kernel
theorem block004 : TargetCheck.blockCheck 4 = true := by decide +kernel
theorem block005 : TargetCheck.blockCheck 5 = true := by decide +kernel
theorem block006 : TargetCheck.blockCheck 6 = true := by decide +kernel
theorem block007 : TargetCheck.blockCheck 7 = true := by decide +kernel
theorem block008 : TargetCheck.blockCheck 8 = true := by decide +kernel
theorem block009 : TargetCheck.blockCheck 9 = true := by decide +kernel
theorem block010 : TargetCheck.blockCheck 10 = true := by decide +kernel
theorem block011 : TargetCheck.blockCheck 11 = true := by decide +kernel
theorem block012 : TargetCheck.blockCheck 12 = true := by decide +kernel
theorem block013 : TargetCheck.blockCheck 13 = true := by decide +kernel
theorem block014 : TargetCheck.blockCheck 14 = true := by decide +kernel
theorem block015 : TargetCheck.blockCheck 15 = true := by decide +kernel
theorem block016 : TargetCheck.blockCheck 16 = true := by decide +kernel
theorem block017 : TargetCheck.blockCheck 17 = true := by decide +kernel
theorem block018 : TargetCheck.blockCheck 18 = true := by decide +kernel
theorem block019 : TargetCheck.blockCheck 19 = true := by decide +kernel
theorem block020 : TargetCheck.blockCheck 20 = true := by decide +kernel
theorem block021 : TargetCheck.blockCheck 21 = true := by decide +kernel
theorem block022 : TargetCheck.blockCheck 22 = true := by decide +kernel
theorem block023 : TargetCheck.blockCheck 23 = true := by decide +kernel
theorem block024 : TargetCheck.blockCheck 24 = true := by decide +kernel
theorem block025 : TargetCheck.blockCheck 25 = true := by decide +kernel
theorem block026 : TargetCheck.blockCheck 26 = true := by decide +kernel
theorem block027 : TargetCheck.blockCheck 27 = true := by decide +kernel
theorem block028 : TargetCheck.blockCheck 28 = true := by decide +kernel
theorem block029 : TargetCheck.blockCheck 29 = true := by decide +kernel
theorem block030 : TargetCheck.blockCheck 30 = true := by decide +kernel
theorem block031 : TargetCheck.blockCheck 31 = true := by decide +kernel
theorem block032 : TargetCheck.blockCheck 32 = true := by decide +kernel
theorem block033 : TargetCheck.blockCheck 33 = true := by decide +kernel
theorem block034 : TargetCheck.blockCheck 34 = true := by decide +kernel
theorem block035 : TargetCheck.blockCheck 35 = true := by decide +kernel
theorem block036 : TargetCheck.blockCheck 36 = true := by decide +kernel
theorem block037 : TargetCheck.blockCheck 37 = true := by decide +kernel
theorem block038 : TargetCheck.blockCheck 38 = true := by decide +kernel
theorem block039 : TargetCheck.blockCheck 39 = true := by decide +kernel
theorem block040 : TargetCheck.blockCheck 40 = true := by decide +kernel
theorem block041 : TargetCheck.blockCheck 41 = true := by decide +kernel
theorem block042 : TargetCheck.blockCheck 42 = true := by decide +kernel
theorem block043 : TargetCheck.blockCheck 43 = true := by decide +kernel
theorem block044 : TargetCheck.blockCheck 44 = true := by decide +kernel
theorem block045 : TargetCheck.blockCheck 45 = true := by decide +kernel
theorem block046 : TargetCheck.blockCheck 46 = true := by decide +kernel
theorem block047 : TargetCheck.blockCheck 47 = true := by decide +kernel
theorem block048 : TargetCheck.blockCheck 48 = true := by decide +kernel
theorem block049 : TargetCheck.blockCheck 49 = true := by decide +kernel
theorem block050 : TargetCheck.blockCheck 50 = true := by decide +kernel
theorem block051 : TargetCheck.blockCheck 51 = true := by decide +kernel
theorem block052 : TargetCheck.blockCheck 52 = true := by decide +kernel
theorem block053 : TargetCheck.blockCheck 53 = true := by decide +kernel
theorem block054 : TargetCheck.blockCheck 54 = true := by decide +kernel
theorem block055 : TargetCheck.blockCheck 55 = true := by decide +kernel
theorem block056 : TargetCheck.blockCheck 56 = true := by decide +kernel
theorem block057 : TargetCheck.blockCheck 57 = true := by decide +kernel
theorem block058 : TargetCheck.blockCheck 58 = true := by decide +kernel
theorem block059 : TargetCheck.blockCheck 59 = true := by decide +kernel
theorem block060 : TargetCheck.blockCheck 60 = true := by decide +kernel
theorem block061 : TargetCheck.blockCheck 61 = true := by decide +kernel
theorem block062 : TargetCheck.blockCheck 62 = true := by decide +kernel
theorem block063 : TargetCheck.blockCheck 63 = true := by decide +kernel
theorem block064 : TargetCheck.blockCheck 64 = true := by decide +kernel
theorem block065 : TargetCheck.blockCheck 65 = true := by decide +kernel
theorem block066 : TargetCheck.blockCheck 66 = true := by decide +kernel
theorem block067 : TargetCheck.blockCheck 67 = true := by decide +kernel
theorem block068 : TargetCheck.blockCheck 68 = true := by decide +kernel
theorem block069 : TargetCheck.blockCheck 69 = true := by decide +kernel
theorem block070 : TargetCheck.blockCheck 70 = true := by decide +kernel
theorem block071 : TargetCheck.blockCheck 71 = true := by decide +kernel
theorem block072 : TargetCheck.blockCheck 72 = true := by decide +kernel
theorem block073 : TargetCheck.blockCheck 73 = true := by decide +kernel
theorem block074 : TargetCheck.blockCheck 74 = true := by decide +kernel
theorem block075 : TargetCheck.blockCheck 75 = true := by decide +kernel
theorem block076 : TargetCheck.blockCheck 76 = true := by decide +kernel
theorem block077 : TargetCheck.blockCheck 77 = true := by decide +kernel
theorem block078 : TargetCheck.blockCheck 78 = true := by decide +kernel
theorem block079 : TargetCheck.blockCheck 79 = true := by decide +kernel
theorem block080 : TargetCheck.blockCheck 80 = true := by decide +kernel
theorem block081 : TargetCheck.blockCheck 81 = true := by decide +kernel
theorem block082 : TargetCheck.blockCheck 82 = true := by decide +kernel
theorem block083 : TargetCheck.blockCheck 83 = true := by decide +kernel
theorem block084 : TargetCheck.blockCheck 84 = true := by decide +kernel
theorem block085 : TargetCheck.blockCheck 85 = true := by decide +kernel
theorem block086 : TargetCheck.blockCheck 86 = true := by decide +kernel
theorem block087 : TargetCheck.blockCheck 87 = true := by decide +kernel
theorem block088 : TargetCheck.blockCheck 88 = true := by decide +kernel
theorem block089 : TargetCheck.blockCheck 89 = true := by decide +kernel
theorem block090 : TargetCheck.blockCheck 90 = true := by decide +kernel
theorem block091 : TargetCheck.blockCheck 91 = true := by decide +kernel
theorem block092 : TargetCheck.blockCheck 92 = true := by decide +kernel
theorem block093 : TargetCheck.blockCheck 93 = true := by decide +kernel
theorem block094 : TargetCheck.blockCheck 94 = true := by decide +kernel
theorem block095 : TargetCheck.blockCheck 95 = true := by decide +kernel
theorem block096 : TargetCheck.blockCheck 96 = true := by decide +kernel
theorem block097 : TargetCheck.blockCheck 97 = true := by decide +kernel
theorem block098 : TargetCheck.blockCheck 98 = true := by decide +kernel
theorem block099 : TargetCheck.blockCheck 99 = true := by decide +kernel
theorem block100 : TargetCheck.blockCheck 100 = true := by decide +kernel
theorem block101 : TargetCheck.blockCheck 101 = true := by decide +kernel
theorem block102 : TargetCheck.blockCheck 102 = true := by decide +kernel
theorem block103 : TargetCheck.blockCheck 103 = true := by decide +kernel
theorem block104 : TargetCheck.blockCheck 104 = true := by decide +kernel
theorem block105 : TargetCheck.blockCheck 105 = true := by decide +kernel
theorem block106 : TargetCheck.blockCheck 106 = true := by decide +kernel
theorem block107 : TargetCheck.blockCheck 107 = true := by decide +kernel
theorem block108 : TargetCheck.blockCheck 108 = true := by decide +kernel
theorem block109 : TargetCheck.blockCheck 109 = true := by decide +kernel
theorem block110 : TargetCheck.blockCheck 110 = true := by decide +kernel
theorem block111 : TargetCheck.blockCheck 111 = true := by decide +kernel
theorem block112 : TargetCheck.blockCheck 112 = true := by decide +kernel
theorem block113 : TargetCheck.blockCheck 113 = true := by decide +kernel
theorem block114 : TargetCheck.blockCheck 114 = true := by decide +kernel
theorem block115 : TargetCheck.blockCheck 115 = true := by decide +kernel
theorem block116 : TargetCheck.blockCheck 116 = true := by decide +kernel
theorem block117 : TargetCheck.blockCheck 117 = true := by decide +kernel
theorem block118 : TargetCheck.blockCheck 118 = true := by decide +kernel
theorem block119 : TargetCheck.blockCheck 119 = true := by decide +kernel
theorem block120 : TargetCheck.blockCheck 120 = true := by decide +kernel
theorem block121 : TargetCheck.blockCheck 121 = true := by decide +kernel
theorem block122 : TargetCheck.blockCheck 122 = true := by decide +kernel
theorem block123 : TargetCheck.blockCheck 123 = true := by decide +kernel
theorem block124 : TargetCheck.blockCheck 124 = true := by decide +kernel
theorem block125 : TargetCheck.blockCheck 125 = true := by decide +kernel
theorem block126 : TargetCheck.blockCheck 126 = true := by decide +kernel
theorem block127 : TargetCheck.blockCheck 127 = true := by decide +kernel
theorem block128 : TargetCheck.blockCheck 128 = true := by decide +kernel
theorem block129 : TargetCheck.blockCheck 129 = true := by decide +kernel
theorem block130 : TargetCheck.blockCheck 130 = true := by decide +kernel
theorem block131 : TargetCheck.blockCheck 131 = true := by decide +kernel
theorem block132 : TargetCheck.blockCheck 132 = true := by decide +kernel
theorem block133 : TargetCheck.blockCheck 133 = true := by decide +kernel
theorem block134 : TargetCheck.blockCheck 134 = true := by decide +kernel
theorem block135 : TargetCheck.blockCheck 135 = true := by decide +kernel
theorem block136 : TargetCheck.blockCheck 136 = true := by decide +kernel
theorem block137 : TargetCheck.blockCheck 137 = true := by decide +kernel
theorem block138 : TargetCheck.blockCheck 138 = true := by decide +kernel
theorem block139 : TargetCheck.blockCheck 139 = true := by decide +kernel
theorem block140 : TargetCheck.blockCheck 140 = true := by decide +kernel

end SPromote.RewriteFacts
