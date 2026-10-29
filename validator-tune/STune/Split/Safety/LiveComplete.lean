import STune.Split.Safety.LiveFacts00
import STune.Split.Safety.LiveFacts01
import STune.Split.Safety.LiveFacts02
import STune.Split.Safety.LiveFacts03
import STune.Split.Safety.LiveFacts04
import STune.Split.Safety.LiveFacts05
import STune.Split.Safety.LiveFacts06
import STune.Split.Safety.LiveFacts07
import STune.Split.Safety.LiveFacts08
import STune.Split.Safety.LiveFacts09
import STune.Split.Safety.LiveFacts10
import STune.Split.Safety.LiveFacts11
import STune.Split.Safety.LiveFacts12
import STune.Split.Safety.LiveFacts13
import STune.Split.Safety.LiveFacts14
import STune.Split.Safety.LiveFacts15
import STune.Split.Safety.LiveFacts16

-- @ref LLP 0002.003#34-producers — direct operand/carry coverage for actual cursors.
namespace STune.Split.Safety
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks

theorem Live.checked (number : Nat) (bound : number < 135) : Live.chunk number = true := by
  match number with
  | 0 => exact Live.checked000
  | 1 => exact Live.checked001
  | 2 => exact Live.checked002
  | 3 => exact Live.checked003
  | 4 => exact Live.checked004
  | 5 => exact Live.checked005
  | 6 => exact Live.checked006
  | 7 => exact Live.checked007
  | 8 => exact Live.checked008
  | 9 => exact Live.checked009
  | 10 => exact Live.checked010
  | 11 => exact Live.checked011
  | 12 => exact Live.checked012
  | 13 => exact Live.checked013
  | 14 => exact Live.checked014
  | 15 => exact Live.checked015
  | 16 => exact Live.checked016
  | 17 => exact Live.checked017
  | 18 => exact Live.checked018
  | 19 => exact Live.checked019
  | 20 => exact Live.checked020
  | 21 => exact Live.checked021
  | 22 => exact Live.checked022
  | 23 => exact Live.checked023
  | 24 => exact Live.checked024
  | 25 => exact Live.checked025
  | 26 => exact Live.checked026
  | 27 => exact Live.checked027
  | 28 => exact Live.checked028
  | 29 => exact Live.checked029
  | 30 => exact Live.checked030
  | 31 => exact Live.checked031
  | 32 => exact Live.checked032
  | 33 => exact Live.checked033
  | 34 => exact Live.checked034
  | 35 => exact Live.checked035
  | 36 => exact Live.checked036
  | 37 => exact Live.checked037
  | 38 => exact Live.checked038
  | 39 => exact Live.checked039
  | 40 => exact Live.checked040
  | 41 => exact Live.checked041
  | 42 => exact Live.checked042
  | 43 => exact Live.checked043
  | 44 => exact Live.checked044
  | 45 => exact Live.checked045
  | 46 => exact Live.checked046
  | 47 => exact Live.checked047
  | 48 => exact Live.checked048
  | 49 => exact Live.checked049
  | 50 => exact Live.checked050
  | 51 => exact Live.checked051
  | 52 => exact Live.checked052
  | 53 => exact Live.checked053
  | 54 => exact Live.checked054
  | 55 => exact Live.checked055
  | 56 => exact Live.checked056
  | 57 => exact Live.checked057
  | 58 => exact Live.checked058
  | 59 => exact Live.checked059
  | 60 => exact Live.checked060
  | 61 => exact Live.checked061
  | 62 => exact Live.checked062
  | 63 => exact Live.checked063
  | 64 => exact Live.checked064
  | 65 => exact Live.checked065
  | 66 => exact Live.checked066
  | 67 => exact Live.checked067
  | 68 => exact Live.checked068
  | 69 => exact Live.checked069
  | 70 => exact Live.checked070
  | 71 => exact Live.checked071
  | 72 => exact Live.checked072
  | 73 => exact Live.checked073
  | 74 => exact Live.checked074
  | 75 => exact Live.checked075
  | 76 => exact Live.checked076
  | 77 => exact Live.checked077
  | 78 => exact Live.checked078
  | 79 => exact Live.checked079
  | 80 => exact Live.checked080
  | 81 => exact Live.checked081
  | 82 => exact Live.checked082
  | 83 => exact Live.checked083
  | 84 => exact Live.checked084
  | 85 => exact Live.checked085
  | 86 => exact Live.checked086
  | 87 => exact Live.checked087
  | 88 => exact Live.checked088
  | 89 => exact Live.checked089
  | 90 => exact Live.checked090
  | 91 => exact Live.checked091
  | 92 => exact Live.checked092
  | 93 => exact Live.checked093
  | 94 => exact Live.checked094
  | 95 => exact Live.checked095
  | 96 => exact Live.checked096
  | 97 => exact Live.checked097
  | 98 => exact Live.checked098
  | 99 => exact Live.checked099
  | 100 => exact Live.checked100
  | 101 => exact Live.checked101
  | 102 => exact Live.checked102
  | 103 => exact Live.checked103
  | 104 => exact Live.checked104
  | 105 => exact Live.checked105
  | 106 => exact Live.checked106
  | 107 => exact Live.checked107
  | 108 => exact Live.checked108
  | 109 => exact Live.checked109
  | 110 => exact Live.checked110
  | 111 => exact Live.checked111
  | 112 => exact Live.checked112
  | 113 => exact Live.checked113
  | 114 => exact Live.checked114
  | 115 => exact Live.checked115
  | 116 => exact Live.checked116
  | 117 => exact Live.checked117
  | 118 => exact Live.checked118
  | 119 => exact Live.checked119
  | 120 => exact Live.checked120
  | 121 => exact Live.checked121
  | 122 => exact Live.checked122
  | 123 => exact Live.checked123
  | 124 => exact Live.checked124
  | 125 => exact Live.checked125
  | 126 => exact Live.checked126
  | 127 => exact Live.checked127
  | 128 => exact Live.checked128
  | 129 => exact Live.checked129
  | 130 => exact Live.checked130
  | 131 => exact Live.checked131
  | 132 => exact Live.checked132
  | 133 => exact Live.checked133
  | 134 => exact Live.checked134
  | n+135 => omega

theorem Cursor.live_checked (cursor : Cursor) : Live.row cursor.row = true := by
  obtain ⟨chunk,position,rows,within,chunkBound,found,lookup,_,_⟩ :=
    SClean.SourceRows.stored cursor.block.context cursor.index cursor.flow.context cursor.bounds.1 cursor.bounds.2.1
  have checked := Live.checked chunk chunkBound
  unfold Live.chunk at checked
  rw [found] at checked
  have row := Array.all_eq_true.mp checked position within
  simp only [Option.getD_some] at row
  rw [←lookup] at row
  exact row

end STune.Split.Safety
