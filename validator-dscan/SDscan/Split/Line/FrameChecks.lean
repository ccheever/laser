import SDscan.Split.Line.FrameChecks.G09

-- @ref LLP 0002.003#34-producers — extract checked actual direct-frame instruction forms.
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem frame_chunks : (List.range 70).all frameChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
frame_chunk_0,frame_chunk_1,frame_chunk_2,frame_chunk_3,frame_chunk_4,frame_chunk_5,frame_chunk_6,frame_chunk_7,frame_chunk_8,frame_chunk_9,frame_chunk_10,frame_chunk_11,frame_chunk_12,frame_chunk_13,frame_chunk_14,frame_chunk_15,frame_chunk_16,frame_chunk_17,frame_chunk_18,frame_chunk_19,frame_chunk_20,frame_chunk_21,frame_chunk_22,frame_chunk_23,frame_chunk_24,frame_chunk_25,frame_chunk_26,frame_chunk_27,frame_chunk_28,frame_chunk_29,frame_chunk_30,frame_chunk_31,frame_chunk_32,frame_chunk_33,frame_chunk_34,frame_chunk_35,frame_chunk_36,frame_chunk_37,frame_chunk_38,frame_chunk_39,frame_chunk_40,frame_chunk_41,frame_chunk_42,frame_chunk_43,frame_chunk_44,frame_chunk_45,frame_chunk_46,frame_chunk_47,frame_chunk_48,frame_chunk_49,frame_chunk_50,frame_chunk_51,frame_chunk_52,frame_chunk_53,frame_chunk_54,frame_chunk_55,frame_chunk_56,frame_chunk_57,frame_chunk_58,frame_chunk_59,frame_chunk_60,frame_chunk_61,frame_chunk_62,frame_chunk_63,frame_chunk_64,frame_chunk_65,frame_chunk_66,frame_chunk_67,frame_chunk_68,frame_chunk_69,Bool.and_true]

attribute [local irreducible] demandData

theorem source_frame_class (index : Nat) (bound : index < 4423) (instruction : Instr)
    (actual : codeAt index = some instruction) : frameClass instruction = true := by
  have chunk := List.all_eq_true.mp frame_chunks (index/64) (List.mem_range.mpr (by omega))
  have cell := List.all_eq_true.mp chunk (index%64) (List.mem_range.mpr (by omega))
  have position : 64*(index/64)+index%64 = index := by omega
  simpa only [position,frameCheck,actual] using cell

#print axioms source_frame_class
end SDscan.Split.Line
