import SDscan.Split.Line.Prior.ReachChecks.G09

-- @ref LLP 0002.003#34-producers — expose the checked first-obstacle edges.
namespace SDscan.Split.Line.Prior
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem reach_chunks_checked : (List.range 70).all reachChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
reach_chunk_0,reach_chunk_1,reach_chunk_2,reach_chunk_3,reach_chunk_4,reach_chunk_5,reach_chunk_6,reach_chunk_7,reach_chunk_8,reach_chunk_9,reach_chunk_10,reach_chunk_11,reach_chunk_12,reach_chunk_13,reach_chunk_14,reach_chunk_15,reach_chunk_16,reach_chunk_17,reach_chunk_18,reach_chunk_19,reach_chunk_20,reach_chunk_21,reach_chunk_22,reach_chunk_23,reach_chunk_24,reach_chunk_25,reach_chunk_26,reach_chunk_27,reach_chunk_28,reach_chunk_29,reach_chunk_30,reach_chunk_31,reach_chunk_32,reach_chunk_33,reach_chunk_34,reach_chunk_35,reach_chunk_36,reach_chunk_37,reach_chunk_38,reach_chunk_39,reach_chunk_40,reach_chunk_41,reach_chunk_42,reach_chunk_43,reach_chunk_44,reach_chunk_45,reach_chunk_46,reach_chunk_47,reach_chunk_48,reach_chunk_49,reach_chunk_50,reach_chunk_51,reach_chunk_52,reach_chunk_53,reach_chunk_54,reach_chunk_55,reach_chunk_56,reach_chunk_57,reach_chunk_58,reach_chunk_59,reach_chunk_60,reach_chunk_61,reach_chunk_62,reach_chunk_63,reach_chunk_64,reach_chunk_65,reach_chunk_66,reach_chunk_67,reach_chunk_68,reach_chunk_69,Bool.and_true]

attribute [local irreducible] demandData

theorem reach_checked (i : Nat) (bound : i < 4423) : reachCheck i = true := by
  have chunk := List.all_eq_true.mp reach_chunks_checked (i/64) (List.mem_range.mpr (by omega))
  have cell := List.all_eq_true.mp chunk (i%64) (List.mem_range.mpr (by omega))
  have position : 64*(i/64)+i%64 = i := by omega
  simpa only [position] using cell

theorem reached_next (i : Nat) (bound : i < 4423) (marked : reached i = true) (common : Common i)
    (instruction : Instr) (actual : codeAt i = some instruction)
    (j : Nat) (jBound : j < 4423) (edge : j ∈ successors demandData.calls i instruction) : reached j = true := by
  have cert := reach_checked i bound
  simp only [reachCheck,marked,↓reduceIte,commonBit,common,decide_true,actual] at cert
  have next := List.all_eq_true.mp cert j edge
  exact by simpa only [jBound,↓reduceIte] using (Bool.and_eq_true_iff.mp next).2

theorem first_bad (i : Nat) (bound : i < 4423) (marked : reached i = true) (bad : ¬Common i)
    (instruction : Instr) (actual : codeAt i = some instruction) : i ∈ [1832,3361,3669] := by
  have cert := reach_checked i bound
  simp only [reachCheck,marked,↓reduceIte,commonBit,bad,decide_false,actual,decide_eq_true_eq] at cert
  simpa only [Bool.false_eq_true,↓reduceIte,decide_eq_true_eq] using cert
#print axioms reached_next
#print axioms first_bad
end SDscan.Split.Line.Prior
