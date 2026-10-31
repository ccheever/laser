import SDscan.Split.Line.LinkChecks.G09

-- @ref LLP 0002.003#34-producers — recover checked source saved-link forms.
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem link_chunks : (List.range 70).all linkChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
link_chunk_0,link_chunk_1,link_chunk_2,link_chunk_3,link_chunk_4,link_chunk_5,link_chunk_6,link_chunk_7,link_chunk_8,link_chunk_9,link_chunk_10,link_chunk_11,link_chunk_12,link_chunk_13,link_chunk_14,link_chunk_15,link_chunk_16,link_chunk_17,link_chunk_18,link_chunk_19,link_chunk_20,link_chunk_21,link_chunk_22,link_chunk_23,link_chunk_24,link_chunk_25,link_chunk_26,link_chunk_27,link_chunk_28,link_chunk_29,link_chunk_30,link_chunk_31,link_chunk_32,link_chunk_33,link_chunk_34,link_chunk_35,link_chunk_36,link_chunk_37,link_chunk_38,link_chunk_39,link_chunk_40,link_chunk_41,link_chunk_42,link_chunk_43,link_chunk_44,link_chunk_45,link_chunk_46,link_chunk_47,link_chunk_48,link_chunk_49,link_chunk_50,link_chunk_51,link_chunk_52,link_chunk_53,link_chunk_54,link_chunk_55,link_chunk_56,link_chunk_57,link_chunk_58,link_chunk_59,link_chunk_60,link_chunk_61,link_chunk_62,link_chunk_63,link_chunk_64,link_chunk_65,link_chunk_66,link_chunk_67,link_chunk_68,link_chunk_69,Bool.and_true]

attribute [local irreducible] demandData

theorem source_link_class (index : Nat) (bound : index < 4423) (instruction : Instr)
    (actual : codeAt index = some instruction) : linkClass instruction = true := by
  have chunk := List.all_eq_true.mp link_chunks (index/64) (List.mem_range.mpr (by omega))
  have cell := List.all_eq_true.mp chunk (index%64) (List.mem_range.mpr (by omega))
  have position : 64*(index/64)+index%64 = index := by omega
  have both : linkClass instruction = true ∧ returnRegister instruction = true := by
    simpa only [position,linkCheck,actual,Bool.and_eq_true] using cell
  exact both.1

theorem source_return_register (index : Nat) (bound : index < 4423) (instruction : Instr)
    (actual : codeAt index = some instruction) : returnRegister instruction = true := by
  have chunk := List.all_eq_true.mp link_chunks (index/64) (List.mem_range.mpr (by omega))
  have cell := List.all_eq_true.mp chunk (index%64) (List.mem_range.mpr (by omega))
  have position : 64*(index/64)+index%64 = index := by omega
  have both : linkClass instruction = true ∧ returnRegister instruction = true := by
    simpa only [position,linkCheck,actual,Bool.and_eq_true] using cell
  exact both.2

#print axioms source_link_class
end SDscan.Split.Line
