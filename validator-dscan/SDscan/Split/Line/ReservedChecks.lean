import SDscan.Split.Line.ReservedChecks.G09

-- @ref LLP 0002.003#34-producers — extract semantic reserved-state preservation from the finite source certificate.
namespace SDscan.Split.Line
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem reserved_chunks : (List.range 70).all reservedChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
reserved_chunk_0,reserved_chunk_1,reserved_chunk_2,reserved_chunk_3,reserved_chunk_4,reserved_chunk_5,reserved_chunk_6,reserved_chunk_7,reserved_chunk_8,reserved_chunk_9,reserved_chunk_10,reserved_chunk_11,reserved_chunk_12,reserved_chunk_13,reserved_chunk_14,reserved_chunk_15,reserved_chunk_16,reserved_chunk_17,reserved_chunk_18,reserved_chunk_19,reserved_chunk_20,reserved_chunk_21,reserved_chunk_22,reserved_chunk_23,reserved_chunk_24,reserved_chunk_25,reserved_chunk_26,reserved_chunk_27,reserved_chunk_28,reserved_chunk_29,reserved_chunk_30,reserved_chunk_31,reserved_chunk_32,reserved_chunk_33,reserved_chunk_34,reserved_chunk_35,reserved_chunk_36,reserved_chunk_37,reserved_chunk_38,reserved_chunk_39,reserved_chunk_40,reserved_chunk_41,reserved_chunk_42,reserved_chunk_43,reserved_chunk_44,reserved_chunk_45,reserved_chunk_46,reserved_chunk_47,reserved_chunk_48,reserved_chunk_49,reserved_chunk_50,reserved_chunk_51,reserved_chunk_52,reserved_chunk_53,reserved_chunk_54,reserved_chunk_55,reserved_chunk_56,reserved_chunk_57,reserved_chunk_58,reserved_chunk_59,reserved_chunk_60,reserved_chunk_61,reserved_chunk_62,reserved_chunk_63,reserved_chunk_64,reserved_chunk_65,reserved_chunk_66,reserved_chunk_67,reserved_chunk_68,reserved_chunk_69,Bool.true_and,Bool.and_true]

attribute [local irreducible] demandData

theorem source_reserved (index : Nat) (bound : index < 4423) (instruction : Arm64.Instr)
    (actual : codeAt index = some instruction) : ReservedInstruction instruction := by
  have chunk := List.all_eq_true.mp reserved_chunks (index/64) (List.mem_range.mpr (by omega))
  have cell := List.all_eq_true.mp chunk (index%64) (List.mem_range.mpr (by omega))
  have position : 64*(index/64)+index%64 = index := by omega
  simp only [position,actual] at cell
  exact scan_reserved_sound instruction cell

#print axioms source_reserved
end SDscan.Split.Line
