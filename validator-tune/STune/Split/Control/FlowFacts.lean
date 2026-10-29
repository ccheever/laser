import STune.Split.Control.FlowFacts.G11

-- @ref LLP 0002.003#34-producers — expose all checked instruction side conditions.
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true

theorem flows : (List.range 95).all flowChunk = true := by
  simp only [List.range_succ,List.all_append,List.all_cons,List.all_nil,
    flow_0,flow_1,flow_2,flow_3,flow_4,flow_5,flow_6,flow_7,flow_8,flow_9,flow_10,flow_11,flow_12,flow_13,flow_14,flow_15,flow_16,flow_17,flow_18,flow_19,flow_20,flow_21,flow_22,flow_23,flow_24,flow_25,flow_26,flow_27,flow_28,flow_29,flow_30,flow_31,flow_32,flow_33,flow_34,flow_35,flow_36,flow_37,flow_38,flow_39,flow_40,flow_41,flow_42,flow_43,flow_44,flow_45,flow_46,flow_47,flow_48,flow_49,flow_50,flow_51,flow_52,flow_53,flow_54,flow_55,flow_56,flow_57,flow_58,flow_59,flow_60,flow_61,flow_62,flow_63,flow_64,flow_65,flow_66,flow_67,flow_68,flow_69,flow_70,flow_71,flow_72,flow_73,flow_74,flow_75,flow_76,flow_77,flow_78,flow_79,flow_80,flow_81,flow_82,flow_83,flow_84,flow_85,flow_86,flow_87,flow_88,flow_89,flow_90,flow_91,flow_92,flow_93,flow_94,List.range_zero,Bool.true_and,Bool.and_true]

attribute [local irreducible] proposal controlLive bundle SClean.bundle

theorem flow_checked (index : Nat) (bound : index < 6027) : flowCheck index = true := by
  have chunks := List.all_eq_true.mp flows (index/64) (List.mem_range.mpr (by omega))
  have offset := List.all_eq_true.mp chunks (index%64) (List.mem_range.mpr (by omega))
  have restore : 64*(index/64)+index%64 = index := by omega
  simpa only [restore] using offset

theorem flow_form (index : Nat) (bound : index < 6027) : semanticForm (source index) (selected index) = true :=
  (Bool.and_eq_true_iff.mp (flow_checked index bound)).2

theorem data_scalar_form (instruction : Instr) (checked : dataScalar instruction = true) :
    ∃ summary : SPromote.Static.Effects, SPromote.Static.effects instruction = some summary ∧
      (∀ q ∈ summary.uses, dataLocation q) ∧ 30 ∉ summary.definitions := by
  unfold dataScalar at checked
  cases computed : SPromote.Static.effects instruction with
  | none => simp only [computed,Bool.false_eq_true] at checked
  | some summary =>
    simp only [computed,Bool.and_eq_true] at checked
    refine ⟨summary,rfl,?_,?_⟩
    · intro q member
      exact of_decide_eq_true (List.all_eq_true.mp checked.1 q member)
    · intro present
      have yes := List.contains_iff_mem.mpr present
      rw [yes] at checked
      exact Bool.noConfusion checked.2

theorem call_member (index : Nat) (bound : index < 6027) (off : Addr)
    (actual : source index = .branch true off) : index ∈ controlLive.calls := by
  have checked := flow_checked index bound
  simp only [flowCheck,Bool.and_eq_true] at checked
  have site := checked.1.1.2
  simp only [callSite,actual,Bool.and_eq_true] at site
  exact List.contains_iff_mem.mp site.2

#print axioms flow_checked
end STune.Split.Control
