import SDscan.Split.Line.ContextChecks.G09

-- @ref LLP 0002.003#34-producers — extract semantic replay forms from the checked source certificate.
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem context_chunks : (List.range 70).all contextChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
context_chunk_0,context_chunk_1,context_chunk_2,context_chunk_3,context_chunk_4,context_chunk_5,context_chunk_6,context_chunk_7,context_chunk_8,context_chunk_9,context_chunk_10,context_chunk_11,context_chunk_12,context_chunk_13,context_chunk_14,context_chunk_15,context_chunk_16,context_chunk_17,context_chunk_18,context_chunk_19,context_chunk_20,context_chunk_21,context_chunk_22,context_chunk_23,context_chunk_24,context_chunk_25,context_chunk_26,context_chunk_27,context_chunk_28,context_chunk_29,context_chunk_30,context_chunk_31,context_chunk_32,context_chunk_33,context_chunk_34,context_chunk_35,context_chunk_36,context_chunk_37,context_chunk_38,context_chunk_39,context_chunk_40,context_chunk_41,context_chunk_42,context_chunk_43,context_chunk_44,context_chunk_45,context_chunk_46,context_chunk_47,context_chunk_48,context_chunk_49,context_chunk_50,context_chunk_51,context_chunk_52,context_chunk_53,context_chunk_54,context_chunk_55,context_chunk_56,context_chunk_57,context_chunk_58,context_chunk_59,context_chunk_60,context_chunk_61,context_chunk_62,context_chunk_63,context_chunk_64,context_chunk_65,context_chunk_66,context_chunk_67,context_chunk_68,context_chunk_69,Bool.and_true]

attribute [local irreducible] demandData

theorem source_context (index : Nat) (bound : index < 4423) (instruction : Instr)
    (actual : codeAt index = some instruction) :
    gpFrameEligible instruction = true ∧ contextClass instruction = true := by
  have chunk := List.all_eq_true.mp context_chunks (index/64) (List.mem_range.mpr (by omega))
  have cell := List.all_eq_true.mp chunk (index%64) (List.mem_range.mpr (by omega))
  have position : 64*(index/64)+index%64 = index := by omega
  have data : (gpFrameEligible instruction = true ∧ contextClass instruction = true) ∧
      branchGrid index instruction = true := by
    simpa only [position,contextCheck,actual,Bool.and_eq_true] using cell
  exact data.1

theorem source_branch_grid (index : Nat) (bound : index < 4423) (instruction : Instr)
    (actual : codeAt index = some instruction) : branchGrid index instruction = true := by
  have chunk := List.all_eq_true.mp context_chunks (index/64) (List.mem_range.mpr (by omega))
  have cell := List.all_eq_true.mp chunk (index%64) (List.mem_range.mpr (by omega))
  have position : 64*(index/64)+index%64 = index := by omega
  have data : (gpFrameEligible instruction = true ∧ contextClass instruction = true) ∧
      branchGrid index instruction = true := by
    simpa only [position,contextCheck,actual,Bool.and_eq_true] using cell
  exact data.2

#print axioms source_context
end SDscan.Split.Line
