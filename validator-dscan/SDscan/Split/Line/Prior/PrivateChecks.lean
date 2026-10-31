import SDscan.Split.Line.Prior.PrivateChecks.G09

-- @ref LLP 0002.003#34-producers — expose the checked private-state demand at the preceding scan joins.
namespace SDscan.Split.Line.Prior.Private
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem chunks_checked : (List.range 70).all chunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
private_chunk_0,private_chunk_1,private_chunk_2,private_chunk_3,private_chunk_4,private_chunk_5,private_chunk_6,private_chunk_7,private_chunk_8,private_chunk_9,private_chunk_10,private_chunk_11,private_chunk_12,private_chunk_13,private_chunk_14,private_chunk_15,private_chunk_16,private_chunk_17,private_chunk_18,private_chunk_19,private_chunk_20,private_chunk_21,private_chunk_22,private_chunk_23,private_chunk_24,private_chunk_25,private_chunk_26,private_chunk_27,private_chunk_28,private_chunk_29,private_chunk_30,private_chunk_31,private_chunk_32,private_chunk_33,private_chunk_34,private_chunk_35,private_chunk_36,private_chunk_37,private_chunk_38,private_chunk_39,private_chunk_40,private_chunk_41,private_chunk_42,private_chunk_43,private_chunk_44,private_chunk_45,private_chunk_46,private_chunk_47,private_chunk_48,private_chunk_49,private_chunk_50,private_chunk_51,private_chunk_52,private_chunk_53,private_chunk_54,private_chunk_55,private_chunk_56,private_chunk_57,private_chunk_58,private_chunk_59,private_chunk_60,private_chunk_61,private_chunk_62,private_chunk_63,private_chunk_64,private_chunk_65,private_chunk_66,private_chunk_67,private_chunk_68,private_chunk_69,Bool.and_true]
attribute [local irreducible] demandData

theorem at_checked (i : Nat) (bound : i < 4423) : check i = true := by
  have part := List.all_eq_true.mp chunks_checked (i/64) (List.mem_range.mpr (by omega))
  have cell := List.all_eq_true.mp part (i%64) (List.mem_range.mpr (by omega))
  have numeric : 64*(i/64)+i%64 = i := by omega
  simpa only [numeric] using cell

theorem joins_demand : row 1889 = 167771904 ∧ row 3446 = 167771904 ∧
    row 3677 = 167771904 ∧ row 3719 = 167771904 := by decide +kernel
theorem helper_cells_dead :
    [1889,3446,3677,3719].all (fun i =>
      [8384,8392,8400,8408,8416,2272,2280,2224,2808,2288,18088,18096].all (fun offset =>
        !(row i).testBit (Dead.data.slots.idxOf offset))) = true := by decide +kernel
#print axioms helper_cells_dead
#print axioms joins_demand
end SDscan.Split.Line.Prior.Private
