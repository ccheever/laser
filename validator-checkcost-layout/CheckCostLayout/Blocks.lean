import CheckCostLayout.Blocks00
import CheckCostLayout.Blocks01
import CheckCostLayout.Blocks02
import CheckCostLayout.Blocks03
import CheckCostLayout.Blocks04
import CheckCostLayout.Blocks05
import CheckCostLayout.Blocks06
import CheckCostLayout.Blocks07
import CheckCostLayout.Blocks08
import CheckCostLayout.Blocks09
import CheckCostLayout.Blocks10
import CheckCostLayout.Blocks11
import CheckCostLayout.Blocks12
import CheckCostLayout.Blocks13
import CheckCostLayout.Blocks14
import CheckCostLayout.Blocks15
import CheckCostLayout.Blocks16
import CheckCostLayout.Blocks17
import CheckCostLayout.Blocks18
import CheckCostLayout.Blocks19
import CheckCostLayout.Blocks20
import CheckCostLayout.Blocks21
import CheckCostLayout.Blocks22
import CheckCostLayout.Blocks23
import CheckCostLayout.Blocks24
import CheckCostLayout.Blocks25
import CheckCostLayout.Blocks26
import CheckCostLayout.Blocks27
import CheckCostLayout.Blocks28
import CheckCostLayout.Blocks29

-- [inferred] Generated; preserve the original statement span.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
namespace CheckCostLayout.Blocks
open Layout Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

open Layout.Dscan

theorem all_blocks : blocks.all accepted = true :=
  blocks_of_range (range_append group_00 (range_append group_01 (range_append group_02 (range_append group_03 (range_append group_04 (range_append group_05 (range_append group_06 (range_append group_07 (range_append group_08 (range_append group_09 (range_append group_10 (range_append group_11 (range_append group_12 (range_append group_13 (range_append group_14 (range_append group_15 (range_append group_16 (range_append group_17 (range_append group_18 (range_append group_19 (range_append group_20 (range_append group_21 (range_append group_22 (range_append group_23 (range_append group_24 (range_append group_25 (range_append group_26 (range_append group_27 (range_append group_28 group_29)))))))))))))))))))))))))))))

theorem blocks_checked : map.blocks.all (fun b =>
    block map oldWords words b || opaqueBlock oldWords words b) = true := by
  change blocks.all (fun b => block map oldWords words b || opaqueBlock oldWords words b) = true
  have equal : (fun b => block map oldWords words b || opaqueBlock oldWords words b) = accepted :=
    funext accepted_eq
  rw [equal]
  exact all_blocks

#print axioms blocks_checked
end CheckCostLayout.Blocks
