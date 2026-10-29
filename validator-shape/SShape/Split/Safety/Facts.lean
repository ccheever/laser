import SShape.Split.Safety.Facts00
import SShape.Split.Safety.Facts01
import SShape.Split.Safety.Facts02
import SShape.Split.Safety.Facts03
import SShape.Split.Safety.Facts04
import SShape.Split.Safety.Facts05
import SShape.Split.Safety.Facts06

-- @ref LLP 0002.003#34-producers — expose the total checked local liveness relation.
namespace SShape.Split.Safety.Local
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
attribute [local irreducible] data
theorem chunks (b : Nat) (bound : b < 70) : chunk b = true := by
  match b with
  | 0 => exact checked00
  | 1 => exact checked01
  | 2 => exact checked02
  | 3 => exact checked03
  | 4 => exact checked04
  | 5 => exact checked05
  | 6 => exact checked06
  | 7 => exact checked07
  | 8 => exact checked08
  | 9 => exact checked09
  | 10 => exact checked10
  | 11 => exact checked11
  | 12 => exact checked12
  | 13 => exact checked13
  | 14 => exact checked14
  | 15 => exact checked15
  | 16 => exact checked16
  | 17 => exact checked17
  | 18 => exact checked18
  | 19 => exact checked19
  | 20 => exact checked20
  | 21 => exact checked21
  | 22 => exact checked22
  | 23 => exact checked23
  | 24 => exact checked24
  | 25 => exact checked25
  | 26 => exact checked26
  | 27 => exact checked27
  | 28 => exact checked28
  | 29 => exact checked29
  | 30 => exact checked30
  | 31 => exact checked31
  | 32 => exact checked32
  | 33 => exact checked33
  | 34 => exact checked34
  | 35 => exact checked35
  | 36 => exact checked36
  | 37 => exact checked37
  | 38 => exact checked38
  | 39 => exact checked39
  | 40 => exact checked40
  | 41 => exact checked41
  | 42 => exact checked42
  | 43 => exact checked43
  | 44 => exact checked44
  | 45 => exact checked45
  | 46 => exact checked46
  | 47 => exact checked47
  | 48 => exact checked48
  | 49 => exact checked49
  | 50 => exact checked50
  | 51 => exact checked51
  | 52 => exact checked52
  | 53 => exact checked53
  | 54 => exact checked54
  | 55 => exact checked55
  | 56 => exact checked56
  | 57 => exact checked57
  | 58 => exact checked58
  | 59 => exact checked59
  | 60 => exact checked60
  | 61 => exact checked61
  | 62 => exact checked62
  | 63 => exact checked63
  | 64 => exact checked64
  | 65 => exact checked65
  | 66 => exact checked66
  | 67 => exact checked67
  | 68 => exact checked68
  | 69 => exact checked69
  | n+70 => omega

theorem checked (i : Nat) (bound : i < 4419) : check i = true := by
  have all := List.all_eq_true.mp (chunks (i/64) (by omega)) (i%64) (List.mem_range.mpr (by omega))
  have restore : 64*(i/64)+i%64 = i := by omega
  simpa only [restore] using all

end SShape.Split.Safety.Local
