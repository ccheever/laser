import Layout.Dscan.SliceG.Blocks00
import Layout.Dscan.SliceG.Blocks01
import Layout.Dscan.SliceG.Blocks02
import Layout.Dscan.SliceG.Blocks03
import Layout.Dscan.SliceG.Blocks04
import Layout.Dscan.SliceG.Blocks05
import Layout.Dscan.SliceG.Blocks06
import Layout.Dscan.SliceG.Blocks07
import Layout.Dscan.SliceG.Blocks08
import Layout.Dscan.SliceG.Blocks09
import Layout.Dscan.SliceG.Blocks10
import Layout.Dscan.SliceG.Blocks11
import Layout.Dscan.SliceG.Blocks12
import Layout.Dscan.SliceG.Blocks13
import Layout.Dscan.SliceG.Blocks14
import Layout.Dscan.SliceG.Blocks15
import Layout.Dscan.SliceG.Blocks16
import Layout.Dscan.SliceG.Blocks17
import Layout.Dscan.SliceG.Blocks18
import Layout.Dscan.SliceG.Blocks19
import Layout.Dscan.SliceG.Blocks20
import Layout.Dscan.SliceG.Blocks21
import Layout.Dscan.SliceG.Blocks22
import Layout.Dscan.SliceG.Blocks23
import Layout.Dscan.SliceG.Blocks24
import Layout.Dscan.SliceG.Blocks25
import Layout.Dscan.SliceG.Blocks26
import Layout.Dscan.SliceG.Blocks27
import Layout.Dscan.SliceG.Blocks28
import Layout.Dscan.SliceG.Blocks29

/-! [observed] All 940 local block certificates, including opaque holes.
-- @ref LLP 0002.003#34-producers — staging composes proofs rather than trusting evaluated results.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000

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
end Layout.Dscan.SliceG
