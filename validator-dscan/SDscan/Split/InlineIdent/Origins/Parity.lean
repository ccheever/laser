import SDscan.Split.InlineIdent.Origins.Parity07

-- [observed] Complete checked frame-base parity.
-- @ref LLP 0002.003#34-producers — assemble the bounded checks without re-evaluating image data.
namespace SDscan.Split.InlineIdent
open Validator
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem frame_parity_all : (List.range 95).all frameParityChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
    frame_parity_00,frame_parity_01,frame_parity_02,frame_parity_03,frame_parity_04,frame_parity_05,frame_parity_06,frame_parity_07,frame_parity_08,frame_parity_09,frame_parity_10,frame_parity_11,
    frame_parity_12,frame_parity_13,frame_parity_14,frame_parity_15,frame_parity_16,frame_parity_17,frame_parity_18,frame_parity_19,frame_parity_20,frame_parity_21,frame_parity_22,frame_parity_23,
    frame_parity_24,frame_parity_25,frame_parity_26,frame_parity_27,frame_parity_28,frame_parity_29,frame_parity_30,frame_parity_31,frame_parity_32,frame_parity_33,frame_parity_34,frame_parity_35,
    frame_parity_36,frame_parity_37,frame_parity_38,frame_parity_39,frame_parity_40,frame_parity_41,frame_parity_42,frame_parity_43,frame_parity_44,frame_parity_45,frame_parity_46,frame_parity_47,
    frame_parity_48,frame_parity_49,frame_parity_50,frame_parity_51,frame_parity_52,frame_parity_53,frame_parity_54,frame_parity_55,frame_parity_56,frame_parity_57,frame_parity_58,frame_parity_59,
    frame_parity_60,frame_parity_61,frame_parity_62,frame_parity_63,frame_parity_64,frame_parity_65,frame_parity_66,frame_parity_67,frame_parity_68,frame_parity_69,frame_parity_70,frame_parity_71,
    frame_parity_72,frame_parity_73,frame_parity_74,frame_parity_75,frame_parity_76,frame_parity_77,frame_parity_78,frame_parity_79,frame_parity_80,frame_parity_81,frame_parity_82,frame_parity_83,
    frame_parity_84,frame_parity_85,frame_parity_86,frame_parity_87,frame_parity_88,frame_parity_89,frame_parity_90,frame_parity_91,frame_parity_92,frame_parity_93,frame_parity_94,
    Bool.true_and,Bool.and_true]

theorem frame_parity_checked (index : Nat) (bound : index < 6027) : frameParityAt index = true := by
  have block := List.all_eq_true.mp frame_parity_all (index/64) (List.mem_range.mpr (by omega))
  have row := List.all_eq_true.mp block (index%64) (List.mem_range.mpr (by omega))
  simpa only [show 64*(index/64)+index%64 = index by omega] using row

end SDscan.Split.InlineIdent
