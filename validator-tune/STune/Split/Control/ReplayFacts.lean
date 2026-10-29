import STune.Split.Control.ReplayFacts.G15

-- @ref LLP 0002.003#34-producers — expose the complete checked control replay.
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

theorem replays : (List.range 121).all replayChunk = true := by
  simp only [List.range_succ,List.all_append,List.all_cons,List.all_nil,
    replay_0,replay_1,replay_2,replay_3,replay_4,replay_5,replay_6,replay_7,replay_8,replay_9,replay_10,replay_11,replay_12,replay_13,replay_14,replay_15,replay_16,replay_17,replay_18,replay_19,replay_20,replay_21,replay_22,replay_23,replay_24,replay_25,replay_26,replay_27,replay_28,replay_29,replay_30,replay_31,replay_32,replay_33,replay_34,replay_35,replay_36,replay_37,replay_38,replay_39,replay_40,replay_41,replay_42,replay_43,replay_44,replay_45,replay_46,replay_47,replay_48,replay_49,replay_50,replay_51,replay_52,replay_53,replay_54,replay_55,replay_56,replay_57,replay_58,replay_59,replay_60,replay_61,replay_62,replay_63,replay_64,replay_65,replay_66,replay_67,replay_68,replay_69,replay_70,replay_71,replay_72,replay_73,replay_74,replay_75,replay_76,replay_77,replay_78,replay_79,replay_80,replay_81,replay_82,replay_83,replay_84,replay_85,replay_86,replay_87,replay_88,replay_89,replay_90,replay_91,replay_92,replay_93,replay_94,replay_95,replay_96,replay_97,replay_98,replay_99,replay_100,replay_101,replay_102,replay_103,replay_104,replay_105,replay_106,replay_107,replay_108,replay_109,replay_110,replay_111,replay_112,replay_113,replay_114,replay_115,replay_116,replay_117,replay_118,replay_119,replay_120,List.range_zero,Bool.true_and,Bool.and_true]

attribute [local irreducible] proposal controlLive

theorem replay_checked (number : Nat) (bound : number < 964) : replayCheck (blockAt number) = true := by
  have chunks := List.all_eq_true.mp replays (number/8) (List.mem_range.mpr (by omega))
  have offset := List.all_eq_true.mp chunks (number%8) (List.mem_range.mpr (by omega))
  have restore : 8*(number/8)+number%8 = number := by omega
  simpa only [restore] using offset

#print axioms replay_checked
end STune.Split.Control
