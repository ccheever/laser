import SDscan.Split.Line.Prior.KeyChecks.G09

-- @ref LLP 0002.003#34-producers — extract the checked physical operand bounds.
namespace SDscan.Split.Line.Prior
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem chunks_checked : (List.range 70).all keyChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
key_chunk_0,key_chunk_1,key_chunk_2,key_chunk_3,key_chunk_4,key_chunk_5,key_chunk_6,key_chunk_7,key_chunk_8,key_chunk_9,key_chunk_10,key_chunk_11,key_chunk_12,key_chunk_13,key_chunk_14,key_chunk_15,key_chunk_16,key_chunk_17,key_chunk_18,key_chunk_19,key_chunk_20,key_chunk_21,key_chunk_22,key_chunk_23,key_chunk_24,key_chunk_25,key_chunk_26,key_chunk_27,key_chunk_28,key_chunk_29,key_chunk_30,key_chunk_31,key_chunk_32,key_chunk_33,key_chunk_34,key_chunk_35,key_chunk_36,key_chunk_37,key_chunk_38,key_chunk_39,key_chunk_40,key_chunk_41,key_chunk_42,key_chunk_43,key_chunk_44,key_chunk_45,key_chunk_46,key_chunk_47,key_chunk_48,key_chunk_49,key_chunk_50,key_chunk_51,key_chunk_52,key_chunk_53,key_chunk_54,key_chunk_55,key_chunk_56,key_chunk_57,key_chunk_58,key_chunk_59,key_chunk_60,key_chunk_61,key_chunk_62,key_chunk_63,key_chunk_64,key_chunk_65,key_chunk_66,key_chunk_67,key_chunk_68,key_chunk_69,Bool.and_true]

attribute [local irreducible] demandData

theorem inputs (i : Nat) (bound : i < 4423) (instruction : Instr) (actual : codeAt i = some instruction)
    (key : Nat) (used : key ∈ (effects instruction).1) : key ∈ Empty.allKeys := by
  have chunk := List.all_eq_true.mp chunks_checked (i/64) (List.mem_range.mpr (by omega))
  have cell := List.all_eq_true.mp chunk (i%64) (List.mem_range.mpr (by omega))
  have position : 64*(i/64)+i%64 = i := by omega
  simp only [position,keyCheck,actual] at cell
  exact List.mem_range.mpr (of_decide_eq_true (List.all_eq_true.mp cell key used))
#print axioms inputs
end SDscan.Split.Line.Prior
