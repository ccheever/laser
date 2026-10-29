import STune.Split.Control.SourceFormFacts

/-!
[inferred] Expose the literal memory-form checks without recomputing them.
-- @ref LLP 0002.003#34-producers — use checked memory forms in source provenance.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem sourceForms_chunks : (List.range 141).all sourceFormsChunk = true := by
  simp only [List.range_succ,List.all_append,List.all_cons,List.all_nil,
    sourceForms_0,sourceForms_1,sourceForms_2,sourceForms_3,sourceForms_4,sourceForms_5,sourceForms_6,sourceForms_7,sourceForms_8,sourceForms_9,sourceForms_10,sourceForms_11,sourceForms_12,sourceForms_13,sourceForms_14,sourceForms_15,sourceForms_16,sourceForms_17,sourceForms_18,sourceForms_19,sourceForms_20,sourceForms_21,sourceForms_22,sourceForms_23,sourceForms_24,sourceForms_25,sourceForms_26,sourceForms_27,sourceForms_28,sourceForms_29,sourceForms_30,sourceForms_31,sourceForms_32,sourceForms_33,sourceForms_34,sourceForms_35,sourceForms_36,sourceForms_37,sourceForms_38,sourceForms_39,sourceForms_40,sourceForms_41,sourceForms_42,sourceForms_43,sourceForms_44,sourceForms_45,sourceForms_46,sourceForms_47,sourceForms_48,sourceForms_49,sourceForms_50,sourceForms_51,sourceForms_52,sourceForms_53,sourceForms_54,sourceForms_55,sourceForms_56,sourceForms_57,sourceForms_58,sourceForms_59,sourceForms_60,sourceForms_61,sourceForms_62,sourceForms_63,sourceForms_64,sourceForms_65,sourceForms_66,sourceForms_67,sourceForms_68,sourceForms_69,sourceForms_70,sourceForms_71,sourceForms_72,sourceForms_73,sourceForms_74,sourceForms_75,sourceForms_76,sourceForms_77,sourceForms_78,sourceForms_79,sourceForms_80,sourceForms_81,sourceForms_82,sourceForms_83,sourceForms_84,sourceForms_85,sourceForms_86,sourceForms_87,sourceForms_88,sourceForms_89,sourceForms_90,sourceForms_91,sourceForms_92,sourceForms_93,sourceForms_94,sourceForms_95,sourceForms_96,sourceForms_97,sourceForms_98,sourceForms_99,sourceForms_100,sourceForms_101,sourceForms_102,sourceForms_103,sourceForms_104,sourceForms_105,sourceForms_106,sourceForms_107,sourceForms_108,sourceForms_109,sourceForms_110,sourceForms_111,sourceForms_112,sourceForms_113,sourceForms_114,sourceForms_115,sourceForms_116,sourceForms_117,sourceForms_118,sourceForms_119,sourceForms_120,sourceForms_121,sourceForms_122,sourceForms_123,sourceForms_124,sourceForms_125,sourceForms_126,sourceForms_127,sourceForms_128,sourceForms_129,sourceForms_130,sourceForms_131,sourceForms_132,sourceForms_133,sourceForms_134,sourceForms_135,sourceForms_136,sourceForms_137,sourceForms_138,sourceForms_139,sourceForms_140,List.range_zero,Bool.true_and,Bool.and_true]

attribute [local irreducible] proposal bundle SClean.bundle SClean.Position.source

theorem old_memory_form (index : Nat) (bound : index < 8985) : oldMemoryForm index = true := by
  have chunk := List.all_eq_true.mp sourceForms_chunks (index/64) (List.mem_range.mpr (by omega))
  simp only [sourceFormsChunk,Bool.and_eq_true] at chunk
  have found := List.all_eq_true.mp chunk.1 (index%64) (List.mem_range.mpr (by omega))
  have restore : 64*(index/64)+index%64 = index := by omega
  simpa only [restore] using found

theorem source_frame_form (index : Nat) (bound : index < 6027) : frameForm (source index) = true := by
  have chunk := List.all_eq_true.mp sourceForms_chunks (index/64) (List.mem_range.mpr (by omega))
  simp only [sourceFormsChunk,Bool.and_eq_true] at chunk
  have found := List.all_eq_true.mp chunk.2 (index%64) (List.mem_range.mpr (by omega))
  have restore : 64*(index/64)+index%64 = index := by omega
  simpa only [restore] using found

#print axioms old_memory_form
#print axioms source_frame_form
end STune.Split.Control
