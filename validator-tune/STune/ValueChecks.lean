import STune.ValueChecks.G00
import STune.ValueChecks.G01
import STune.ValueChecks.G02
import STune.ValueChecks.G03
import STune.ValueChecks.G04
import STune.ValueChecks.G05
import STune.ValueChecks.G06
import STune.ValueChecks.G07

-- @ref LLP 0002.003#34-producers — bounded kernel re-derivation of literal facts.
namespace STune.ValueChecks
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
theorem chunks : (Array.range 61).all Symbolic.chunk = true := by
  apply Array.all_eq_true.mpr
  intro index bound
  have limit : index < 61 := by simpa only [Array.size_range] using bound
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
  | rest+61 => omega
end STune.ValueChecks
