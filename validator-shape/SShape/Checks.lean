import SShape.Checker

-- @ref LLP 0002.003#34-producers — kernel re-derivation of all 4419 source sites.
namespace SShape.Checks
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem block000 : Checker.chunk 0 = true := by decide +kernel
theorem block001 : Checker.chunk 1 = true := by decide +kernel
theorem block002 : Checker.chunk 2 = true := by decide +kernel
theorem block003 : Checker.chunk 3 = true := by decide +kernel
theorem block004 : Checker.chunk 4 = true := by decide +kernel
theorem block005 : Checker.chunk 5 = true := by decide +kernel
theorem block006 : Checker.chunk 6 = true := by decide +kernel
theorem block007 : Checker.chunk 7 = true := by decide +kernel
theorem block008 : Checker.chunk 8 = true := by decide +kernel
theorem block009 : Checker.chunk 9 = true := by decide +kernel
theorem block010 : Checker.chunk 10 = true := by decide +kernel
theorem block011 : Checker.chunk 11 = true := by decide +kernel
theorem block012 : Checker.chunk 12 = true := by decide +kernel
theorem block013 : Checker.chunk 13 = true := by decide +kernel
theorem block014 : Checker.chunk 14 = true := by decide +kernel
theorem block015 : Checker.chunk 15 = true := by decide +kernel
theorem block016 : Checker.chunk 16 = true := by decide +kernel
theorem block017 : Checker.chunk 17 = true := by decide +kernel
theorem block018 : Checker.chunk 18 = true := by decide +kernel
theorem block019 : Checker.chunk 19 = true := by decide +kernel
theorem block020 : Checker.chunk 20 = true := by decide +kernel
theorem block021 : Checker.chunk 21 = true := by decide +kernel
theorem block022 : Checker.chunk 22 = true := by decide +kernel
theorem block023 : Checker.chunk 23 = true := by decide +kernel
theorem block024 : Checker.chunk 24 = true := by decide +kernel
theorem block025 : Checker.chunk 25 = true := by decide +kernel
theorem block026 : Checker.chunk 26 = true := by decide +kernel
theorem block027 : Checker.chunk 27 = true := by decide +kernel
theorem block028 : Checker.chunk 28 = true := by decide +kernel
theorem block029 : Checker.chunk 29 = true := by decide +kernel
theorem block030 : Checker.chunk 30 = true := by decide +kernel
theorem block031 : Checker.chunk 31 = true := by decide +kernel
theorem block032 : Checker.chunk 32 = true := by decide +kernel
theorem block033 : Checker.chunk 33 = true := by decide +kernel
theorem block034 : Checker.chunk 34 = true := by decide +kernel
theorem block035 : Checker.chunk 35 = true := by decide +kernel
theorem block036 : Checker.chunk 36 = true := by decide +kernel
theorem block037 : Checker.chunk 37 = true := by decide +kernel
theorem block038 : Checker.chunk 38 = true := by decide +kernel
theorem block039 : Checker.chunk 39 = true := by decide +kernel
theorem block040 : Checker.chunk 40 = true := by decide +kernel
theorem block041 : Checker.chunk 41 = true := by decide +kernel
theorem block042 : Checker.chunk 42 = true := by decide +kernel
theorem block043 : Checker.chunk 43 = true := by decide +kernel
theorem block044 : Checker.chunk 44 = true := by decide +kernel
theorem block045 : Checker.chunk 45 = true := by decide +kernel
theorem block046 : Checker.chunk 46 = true := by decide +kernel
theorem block047 : Checker.chunk 47 = true := by decide +kernel
theorem block048 : Checker.chunk 48 = true := by decide +kernel
theorem block049 : Checker.chunk 49 = true := by decide +kernel
theorem block050 : Checker.chunk 50 = true := by decide +kernel
theorem block051 : Checker.chunk 51 = true := by decide +kernel
theorem block052 : Checker.chunk 52 = true := by decide +kernel
theorem block053 : Checker.chunk 53 = true := by decide +kernel
theorem block054 : Checker.chunk 54 = true := by decide +kernel
theorem block055 : Checker.chunk 55 = true := by decide +kernel
theorem block056 : Checker.chunk 56 = true := by decide +kernel
theorem block057 : Checker.chunk 57 = true := by decide +kernel
theorem block058 : Checker.chunk 58 = true := by decide +kernel
theorem block059 : Checker.chunk 59 = true := by decide +kernel
theorem block060 : Checker.chunk 60 = true := by decide +kernel
theorem block061 : Checker.chunk 61 = true := by decide +kernel
theorem block062 : Checker.chunk 62 = true := by decide +kernel
theorem block063 : Checker.chunk 63 = true := by decide +kernel
theorem block064 : Checker.chunk 64 = true := by decide +kernel
theorem block065 : Checker.chunk 65 = true := by decide +kernel
theorem block066 : Checker.chunk 66 = true := by decide +kernel
theorem block067 : Checker.chunk 67 = true := by decide +kernel
theorem block068 : Checker.chunk 68 = true := by decide +kernel
theorem block069 : Checker.chunk 69 = true := by decide +kernel
theorem chunks : (List.range 70).all Checker.chunk = true := by
  apply List.all_eq_true.mpr
  intro index member
  have limit : index < 70 := List.mem_range.mp member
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
  | n+70 => omega
end SShape.Checks
