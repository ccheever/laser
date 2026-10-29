import STune.Split.Values.Checks.G00
import STune.Split.Values.Checks.G01
import STune.Split.Values.Checks.G02
import STune.Split.Values.Checks.G03
import STune.Split.Values.Checks.G04
import STune.Split.Values.Checks.G05
import STune.Split.Values.Checks.G06
import STune.Split.Values.Checks.G07

-- @ref LLP 0002.003#34-producers — expose the kernel-checked replay at every block.
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal

theorem replayChunks : (Array.range 61).all replayChunk = true := by
  apply Array.all_eq_true.mpr
  intro index bound
  have limit : index < 61 := by simpa only [Array.size_range] using bound
  simp only [Array.getElem_range]
  match index with
  | 0 => exact replay000
  | 1 => exact replay001
  | 2 => exact replay002
  | 3 => exact replay003
  | 4 => exact replay004
  | 5 => exact replay005
  | 6 => exact replay006
  | 7 => exact replay007
  | 8 => exact replay008
  | 9 => exact replay009
  | 10 => exact replay010
  | 11 => exact replay011
  | 12 => exact replay012
  | 13 => exact replay013
  | 14 => exact replay014
  | 15 => exact replay015
  | 16 => exact replay016
  | 17 => exact replay017
  | 18 => exact replay018
  | 19 => exact replay019
  | 20 => exact replay020
  | 21 => exact replay021
  | 22 => exact replay022
  | 23 => exact replay023
  | 24 => exact replay024
  | 25 => exact replay025
  | 26 => exact replay026
  | 27 => exact replay027
  | 28 => exact replay028
  | 29 => exact replay029
  | 30 => exact replay030
  | 31 => exact replay031
  | 32 => exact replay032
  | 33 => exact replay033
  | 34 => exact replay034
  | 35 => exact replay035
  | 36 => exact replay036
  | 37 => exact replay037
  | 38 => exact replay038
  | 39 => exact replay039
  | 40 => exact replay040
  | 41 => exact replay041
  | 42 => exact replay042
  | 43 => exact replay043
  | 44 => exact replay044
  | 45 => exact replay045
  | 46 => exact replay046
  | 47 => exact replay047
  | 48 => exact replay048
  | 49 => exact replay049
  | 50 => exact replay050
  | 51 => exact replay051
  | 52 => exact replay052
  | 53 => exact replay053
  | 54 => exact replay054
  | 55 => exact replay055
  | 56 => exact replay056
  | 57 => exact replay057
  | 58 => exact replay058
  | 59 => exact replay059
  | 60 => exact replay060
  | rest+61 => omega

theorem replay_checked (index : Nat) (bound : index < 964) : replayBlock index = true := by
  have chunkBound : index/16 < 61 := by omega
  have all := Array.all_eq_true.mp replayChunks (index/16) (by simpa using chunkBound)
  rw [Array.getElem_range] at all
  have offsetBound : index%16 < min 16 (964-16*(index/16)) := by omega
  have found := Array.all_eq_true.mp all (index%16) (by simpa using offsetBound)
  rw [Array.getElem_range] at found
  have restore : 16*(index/16)+index%16 = index := by omega
  simpa only [restore] using found

#print axioms replay_checked
end STune.Split.Values
