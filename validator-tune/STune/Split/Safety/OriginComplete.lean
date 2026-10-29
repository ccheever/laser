import STune.Split.Safety.OriginFacts00
import STune.Split.Safety.OriginFacts01
import STune.Split.Safety.OriginFacts02
import STune.Split.Safety.OriginFacts03
import STune.Split.Safety.OriginFacts04
import STune.Split.Safety.OriginFacts05
import STune.Split.Safety.OriginFacts06
import STune.Split.Safety.OriginFacts07
import STune.Split.Safety.OriginFacts08
import STune.Split.Safety.OriginFacts09
import STune.Split.Safety.OriginFacts10
import STune.Split.Safety.OriginFacts11
import STune.Split.Safety.OriginFacts12
import STune.Split.Safety.OriginFacts13
import STune.Split.Safety.OriginFacts14
import STune.Split.Safety.OriginFacts15
import STune.Split.Safety.OriginFacts16
import STune.Split.Safety.OriginFacts17

-- @ref LLP 0002.003#34-producers — original tag coordinates for actual pointer operations.
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal Local.sourceOption SClean.Demand.proposal SClean.BlockData.blocks
  SClean.Position.source SClean.Position.target SClean.Position.point SClean.Position.kept

theorem OriginKinds.checked_chunk (number : Nat) (bound : number < 141) : OriginKinds.chunk number = true := by
  match number with
  | 0 => exact OriginKinds.checked000
  | 1 => exact OriginKinds.checked001
  | 2 => exact OriginKinds.checked002
  | 3 => exact OriginKinds.checked003
  | 4 => exact OriginKinds.checked004
  | 5 => exact OriginKinds.checked005
  | 6 => exact OriginKinds.checked006
  | 7 => exact OriginKinds.checked007
  | 8 => exact OriginKinds.checked008
  | 9 => exact OriginKinds.checked009
  | 10 => exact OriginKinds.checked010
  | 11 => exact OriginKinds.checked011
  | 12 => exact OriginKinds.checked012
  | 13 => exact OriginKinds.checked013
  | 14 => exact OriginKinds.checked014
  | 15 => exact OriginKinds.checked015
  | 16 => exact OriginKinds.checked016
  | 17 => exact OriginKinds.checked017
  | 18 => exact OriginKinds.checked018
  | 19 => exact OriginKinds.checked019
  | 20 => exact OriginKinds.checked020
  | 21 => exact OriginKinds.checked021
  | 22 => exact OriginKinds.checked022
  | 23 => exact OriginKinds.checked023
  | 24 => exact OriginKinds.checked024
  | 25 => exact OriginKinds.checked025
  | 26 => exact OriginKinds.checked026
  | 27 => exact OriginKinds.checked027
  | 28 => exact OriginKinds.checked028
  | 29 => exact OriginKinds.checked029
  | 30 => exact OriginKinds.checked030
  | 31 => exact OriginKinds.checked031
  | 32 => exact OriginKinds.checked032
  | 33 => exact OriginKinds.checked033
  | 34 => exact OriginKinds.checked034
  | 35 => exact OriginKinds.checked035
  | 36 => exact OriginKinds.checked036
  | 37 => exact OriginKinds.checked037
  | 38 => exact OriginKinds.checked038
  | 39 => exact OriginKinds.checked039
  | 40 => exact OriginKinds.checked040
  | 41 => exact OriginKinds.checked041
  | 42 => exact OriginKinds.checked042
  | 43 => exact OriginKinds.checked043
  | 44 => exact OriginKinds.checked044
  | 45 => exact OriginKinds.checked045
  | 46 => exact OriginKinds.checked046
  | 47 => exact OriginKinds.checked047
  | 48 => exact OriginKinds.checked048
  | 49 => exact OriginKinds.checked049
  | 50 => exact OriginKinds.checked050
  | 51 => exact OriginKinds.checked051
  | 52 => exact OriginKinds.checked052
  | 53 => exact OriginKinds.checked053
  | 54 => exact OriginKinds.checked054
  | 55 => exact OriginKinds.checked055
  | 56 => exact OriginKinds.checked056
  | 57 => exact OriginKinds.checked057
  | 58 => exact OriginKinds.checked058
  | 59 => exact OriginKinds.checked059
  | 60 => exact OriginKinds.checked060
  | 61 => exact OriginKinds.checked061
  | 62 => exact OriginKinds.checked062
  | 63 => exact OriginKinds.checked063
  | 64 => exact OriginKinds.checked064
  | 65 => exact OriginKinds.checked065
  | 66 => exact OriginKinds.checked066
  | 67 => exact OriginKinds.checked067
  | 68 => exact OriginKinds.checked068
  | 69 => exact OriginKinds.checked069
  | 70 => exact OriginKinds.checked070
  | 71 => exact OriginKinds.checked071
  | 72 => exact OriginKinds.checked072
  | 73 => exact OriginKinds.checked073
  | 74 => exact OriginKinds.checked074
  | 75 => exact OriginKinds.checked075
  | 76 => exact OriginKinds.checked076
  | 77 => exact OriginKinds.checked077
  | 78 => exact OriginKinds.checked078
  | 79 => exact OriginKinds.checked079
  | 80 => exact OriginKinds.checked080
  | 81 => exact OriginKinds.checked081
  | 82 => exact OriginKinds.checked082
  | 83 => exact OriginKinds.checked083
  | 84 => exact OriginKinds.checked084
  | 85 => exact OriginKinds.checked085
  | 86 => exact OriginKinds.checked086
  | 87 => exact OriginKinds.checked087
  | 88 => exact OriginKinds.checked088
  | 89 => exact OriginKinds.checked089
  | 90 => exact OriginKinds.checked090
  | 91 => exact OriginKinds.checked091
  | 92 => exact OriginKinds.checked092
  | 93 => exact OriginKinds.checked093
  | 94 => exact OriginKinds.checked094
  | 95 => exact OriginKinds.checked095
  | 96 => exact OriginKinds.checked096
  | 97 => exact OriginKinds.checked097
  | 98 => exact OriginKinds.checked098
  | 99 => exact OriginKinds.checked099
  | 100 => exact OriginKinds.checked100
  | 101 => exact OriginKinds.checked101
  | 102 => exact OriginKinds.checked102
  | 103 => exact OriginKinds.checked103
  | 104 => exact OriginKinds.checked104
  | 105 => exact OriginKinds.checked105
  | 106 => exact OriginKinds.checked106
  | 107 => exact OriginKinds.checked107
  | 108 => exact OriginKinds.checked108
  | 109 => exact OriginKinds.checked109
  | 110 => exact OriginKinds.checked110
  | 111 => exact OriginKinds.checked111
  | 112 => exact OriginKinds.checked112
  | 113 => exact OriginKinds.checked113
  | 114 => exact OriginKinds.checked114
  | 115 => exact OriginKinds.checked115
  | 116 => exact OriginKinds.checked116
  | 117 => exact OriginKinds.checked117
  | 118 => exact OriginKinds.checked118
  | 119 => exact OriginKinds.checked119
  | 120 => exact OriginKinds.checked120
  | 121 => exact OriginKinds.checked121
  | 122 => exact OriginKinds.checked122
  | 123 => exact OriginKinds.checked123
  | 124 => exact OriginKinds.checked124
  | 125 => exact OriginKinds.checked125
  | 126 => exact OriginKinds.checked126
  | 127 => exact OriginKinds.checked127
  | 128 => exact OriginKinds.checked128
  | 129 => exact OriginKinds.checked129
  | 130 => exact OriginKinds.checked130
  | 131 => exact OriginKinds.checked131
  | 132 => exact OriginKinds.checked132
  | 133 => exact OriginKinds.checked133
  | 134 => exact OriginKinds.checked134
  | 135 => exact OriginKinds.checked135
  | 136 => exact OriginKinds.checked136
  | 137 => exact OriginKinds.checked137
  | 138 => exact OriginKinds.checked138
  | 139 => exact OriginKinds.checked139
  | 140 => exact OriginKinds.checked140
  | n+141 => omega

theorem OriginKinds.checked (index : Nat) (bound : index < 8985) : OriginKinds.check index = true := by
  have whole := OriginKinds.checked_chunk (index/64) (by omega)
  have offset : index%64 < min 64 (8985-64*(index/64)) := by omega
  have row := Array.all_eq_true.mp whole (index%64) (by simpa using offset)
  rw [Array.getElem_range,show 64*(index/64)+index%64 = index by omega] at row
  exact row

theorem OriginKinds.original_return (index : Nat) (bound : index < 8985)
    (actual : Local.sourceOption index = some (.branchReg 30 true)) : SClean.Position.source index = .branchReg 30 true := by
  have accepted := OriginKinds.checked index bound
  unfold OriginKinds.check at accepted
  rw [actual] at accepted
  exact of_decide_eq_true accepted

theorem OriginKinds.original_saved (index : Nat) (bound : index < 8985) (load : Bool) (offset : Addr)
    (actual : Local.sourceOption index = some (.memory load .x 30 6 (.offset offset))) :
    SClean.Position.source index = .memory load .x 30 6 (.offset offset) := by
  have accepted := OriginKinds.checked index bound
  unfold OriginKinds.check at accepted
  rw [actual] at accepted
  exact of_decide_eq_true accepted

theorem OriginKinds.original_call (index : Nat) (bound : index < 8985) (offset : Addr)
    (actual : Local.sourceOption index = some (.branch true offset)) : ∃ oldOffset, SClean.Position.source index = .branch true oldOffset := by
  have accepted := OriginKinds.checked index bound
  unfold OriginKinds.check at accepted
  rw [actual] at accepted
  change (match SClean.Position.source index with | .branch true _ => true | _ => false) = true at accepted
  split at accepted
  · exact ⟨_,by assumption⟩
  · contradiction

end STune.Split.Safety
