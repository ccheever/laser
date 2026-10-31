import SDscan.Split.Line.RootChecks.G09

-- @ref LLP 0002.003#34-producers — certificate extraction does not assume source semantic soundness.
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem root_chunks : (List.range 70).all rootChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
root_chunk_0,root_chunk_1,root_chunk_2,root_chunk_3,root_chunk_4,root_chunk_5,root_chunk_6,root_chunk_7,root_chunk_8,root_chunk_9,root_chunk_10,root_chunk_11,root_chunk_12,root_chunk_13,root_chunk_14,root_chunk_15,root_chunk_16,root_chunk_17,root_chunk_18,root_chunk_19,root_chunk_20,root_chunk_21,root_chunk_22,root_chunk_23,root_chunk_24,root_chunk_25,root_chunk_26,root_chunk_27,root_chunk_28,root_chunk_29,root_chunk_30,root_chunk_31,root_chunk_32,root_chunk_33,root_chunk_34,root_chunk_35,root_chunk_36,root_chunk_37,root_chunk_38,root_chunk_39,root_chunk_40,root_chunk_41,root_chunk_42,root_chunk_43,root_chunk_44,root_chunk_45,root_chunk_46,root_chunk_47,root_chunk_48,root_chunk_49,root_chunk_50,root_chunk_51,root_chunk_52,root_chunk_53,root_chunk_54,root_chunk_55,root_chunk_56,root_chunk_57,root_chunk_58,root_chunk_59,root_chunk_60,root_chunk_61,root_chunk_62,root_chunk_63,root_chunk_64,root_chunk_65,root_chunk_66,root_chunk_67,root_chunk_68,root_chunk_69,Bool.and_true]

section
attribute [local irreducible] rootData demandData

theorem root_checked (index : Nat) (bound : index < 4423) : rootCheck index = true := by
  have chunk := List.all_eq_true.mp root_chunks (index/64) (List.mem_range.mpr (by omega))
  have cell := List.all_eq_true.mp chunk (index%64) (List.mem_range.mpr (by omega))
  have position : 64*(index/64)+index%64 = index := by omega
  simpa only [position] using cell

end

theorem root_entry_masks : rootRow 0 = rootInitial := by decide +kernel

theorem root_line_masks : rootAt (rootRow 76) 9 = 1 ∧
    rootAt (rootRow 76) 31 = 1 ∧ rootAt (rootRow 76) 32 = 2 := by decide +kernel

#print axioms root_checked
#print axioms root_line_masks
end SDscan.Split.Line
