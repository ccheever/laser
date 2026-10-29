import STune.Checks.G00
import STune.Checks.G01
import STune.Checks.G02
import STune.Checks.G03
import STune.Checks.G04
import STune.Checks.G05
import STune.Checks.G06
import STune.Checks.G07
import STune.Checks.G08
import STune.Checks.G09
import STune.Checks.G10
import STune.Checks.G11

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.Checks
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunks : (Array.range 95).all Checker.chunk = true := by
  apply Array.all_eq_true.mpr
  intro index bound
  have limit : index < 95 := by simpa only [Array.size_range] using bound
  simp only [Array.getElem_range]
  match index with
  | 0 => exact G00.chunk000
  | 1 => exact G00.chunk001
  | 2 => exact G00.chunk002
  | 3 => exact G00.chunk003
  | 4 => exact G00.chunk004
  | 5 => exact G00.chunk005
  | 6 => exact G00.chunk006
  | 7 => exact G00.chunk007
  | 8 => exact G01.chunk008
  | 9 => exact G01.chunk009
  | 10 => exact G01.chunk010
  | 11 => exact G01.chunk011
  | 12 => exact G01.chunk012
  | 13 => exact G01.chunk013
  | 14 => exact G01.chunk014
  | 15 => exact G01.chunk015
  | 16 => exact G02.chunk016
  | 17 => exact G02.chunk017
  | 18 => exact G02.chunk018
  | 19 => exact G02.chunk019
  | 20 => exact G02.chunk020
  | 21 => exact G02.chunk021
  | 22 => exact G02.chunk022
  | 23 => exact G02.chunk023
  | 24 => exact G03.chunk024
  | 25 => exact G03.chunk025
  | 26 => exact G03.chunk026
  | 27 => exact G03.chunk027
  | 28 => exact G03.chunk028
  | 29 => exact G03.chunk029
  | 30 => exact G03.chunk030
  | 31 => exact G03.chunk031
  | 32 => exact G04.chunk032
  | 33 => exact G04.chunk033
  | 34 => exact G04.chunk034
  | 35 => exact G04.chunk035
  | 36 => exact G04.chunk036
  | 37 => exact G04.chunk037
  | 38 => exact G04.chunk038
  | 39 => exact G04.chunk039
  | 40 => exact G05.chunk040
  | 41 => exact G05.chunk041
  | 42 => exact G05.chunk042
  | 43 => exact G05.chunk043
  | 44 => exact G05.chunk044
  | 45 => exact G05.chunk045
  | 46 => exact G05.chunk046
  | 47 => exact G05.chunk047
  | 48 => exact G06.chunk048
  | 49 => exact G06.chunk049
  | 50 => exact G06.chunk050
  | 51 => exact G06.chunk051
  | 52 => exact G06.chunk052
  | 53 => exact G06.chunk053
  | 54 => exact G06.chunk054
  | 55 => exact G06.chunk055
  | 56 => exact G07.chunk056
  | 57 => exact G07.chunk057
  | 58 => exact G07.chunk058
  | 59 => exact G07.chunk059
  | 60 => exact G07.chunk060
  | 61 => exact G07.chunk061
  | 62 => exact G07.chunk062
  | 63 => exact G07.chunk063
  | 64 => exact G08.chunk064
  | 65 => exact G08.chunk065
  | 66 => exact G08.chunk066
  | 67 => exact G08.chunk067
  | 68 => exact G08.chunk068
  | 69 => exact G08.chunk069
  | 70 => exact G08.chunk070
  | 71 => exact G08.chunk071
  | 72 => exact G09.chunk072
  | 73 => exact G09.chunk073
  | 74 => exact G09.chunk074
  | 75 => exact G09.chunk075
  | 76 => exact G09.chunk076
  | 77 => exact G09.chunk077
  | 78 => exact G09.chunk078
  | 79 => exact G09.chunk079
  | 80 => exact G10.chunk080
  | 81 => exact G10.chunk081
  | 82 => exact G10.chunk082
  | 83 => exact G10.chunk083
  | 84 => exact G10.chunk084
  | 85 => exact G10.chunk085
  | 86 => exact G10.chunk086
  | 87 => exact G10.chunk087
  | 88 => exact G11.chunk088
  | 89 => exact G11.chunk089
  | 90 => exact G11.chunk090
  | 91 => exact G11.chunk091
  | 92 => exact G11.chunk092
  | 93 => exact G11.chunk093
  | 94 => exact G11.chunk094
  | rest+95 => omega
end STune.Checks
