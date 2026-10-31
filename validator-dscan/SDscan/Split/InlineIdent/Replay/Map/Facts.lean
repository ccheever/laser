import SDscan.Split.InlineIdent.Replay.Map.Check09

/-! [inferred] Interpret the checked correspondence without assuming a target trace.
-- @ref LLP 0002.003#34-producers — ordinary edges and macro continuations retain real call contexts.
-/
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem origin_replay_all : (List.range 78).all originReplayChunk = true := by
  simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
    origin_replay_chunk_00,origin_replay_chunk_01,origin_replay_chunk_02,origin_replay_chunk_03,origin_replay_chunk_04,origin_replay_chunk_05,origin_replay_chunk_06,origin_replay_chunk_07,
    origin_replay_chunk_08,origin_replay_chunk_09,origin_replay_chunk_10,origin_replay_chunk_11,origin_replay_chunk_12,origin_replay_chunk_13,origin_replay_chunk_14,origin_replay_chunk_15,
    origin_replay_chunk_16,origin_replay_chunk_17,origin_replay_chunk_18,origin_replay_chunk_19,origin_replay_chunk_20,origin_replay_chunk_21,origin_replay_chunk_22,origin_replay_chunk_23,
    origin_replay_chunk_24,origin_replay_chunk_25,origin_replay_chunk_26,origin_replay_chunk_27,origin_replay_chunk_28,origin_replay_chunk_29,origin_replay_chunk_30,origin_replay_chunk_31,
    origin_replay_chunk_32,origin_replay_chunk_33,origin_replay_chunk_34,origin_replay_chunk_35,origin_replay_chunk_36,origin_replay_chunk_37,origin_replay_chunk_38,origin_replay_chunk_39,
    origin_replay_chunk_40,origin_replay_chunk_41,origin_replay_chunk_42,origin_replay_chunk_43,origin_replay_chunk_44,origin_replay_chunk_45,origin_replay_chunk_46,origin_replay_chunk_47,
    origin_replay_chunk_48,origin_replay_chunk_49,origin_replay_chunk_50,origin_replay_chunk_51,origin_replay_chunk_52,origin_replay_chunk_53,origin_replay_chunk_54,origin_replay_chunk_55,
    origin_replay_chunk_56,origin_replay_chunk_57,origin_replay_chunk_58,origin_replay_chunk_59,origin_replay_chunk_60,origin_replay_chunk_61,origin_replay_chunk_62,origin_replay_chunk_63,
    origin_replay_chunk_64,origin_replay_chunk_65,origin_replay_chunk_66,origin_replay_chunk_67,origin_replay_chunk_68,origin_replay_chunk_69,origin_replay_chunk_70,origin_replay_chunk_71,
    origin_replay_chunk_72,origin_replay_chunk_73,origin_replay_chunk_74,origin_replay_chunk_75,origin_replay_chunk_76,origin_replay_chunk_77,
    Bool.true_and,Bool.and_true]

theorem origin_replay_checked (number : Nat) (bound : number < 4938) : originReplayCheck number = true := by
  have chunk := List.all_eq_true.mp origin_replay_all (number/64) (List.mem_range.mpr (by omega))
  have row := List.all_eq_true.mp chunk (number%64) (List.mem_range.mpr (by omega))
  simpa only [show 64*(number/64)+number%64 = number by omega] using row

theorem origin_macro_unique (number : Nat) (bound : number < 4938) :
    ((originRow number).index = 1832 → number = 4568) ∧
    ((originRow number).index = 1889 → number = 4625) ∧
    ((originRow number).index = 3360 → number = 1988) ∧
    ((originRow number).index = 3446 → number = 2074) := by
  exact of_decide_eq_true (Bool.and_eq_true_iff.mp (origin_replay_checked number bound)).1

structure OriginReplayFacts (number replay : Nat) : Prop where
  bound : replay < 4669
  context : (replayRow replay).context = (originRow number).context
  index : (replayRow replay).index = (originRow number).index
  children : (originRow number).index ≠ 1832 → (originRow number).index ≠ 3360 →
    ∀ child ∈ (originRow number).next, ∃ next, originReplay child = some next ∧ next ∈ (replayRow replay).next

theorem origin_replay_facts (number replay : Nat) (bound : number < 4938)
    (mapped : originReplay number = some replay) : OriginReplayFacts number replay := by
  have checked := (Bool.and_eq_true_iff.mp (origin_replay_checked number bound)).2
  rw [mapped] at checked
  obtain ⟨position,children⟩ := Bool.and_eq_true_iff.mp checked
  have positionFacts := of_decide_eq_true position
  refine ⟨positionFacts.1,positionFacts.2.1,positionFacts.2.2,?_⟩
  intro helper inlineSite child member
  rw [if_neg (by omega)] at children
  have childCheck := List.all_eq_true.mp children child member
  cases actual : originReplay child with
  | none => simp [actual] at childCheck
  | some next =>
    exact ⟨next,rfl,of_decide_eq_true (by simpa only [actual] using childCheck)⟩

theorem origin_inline_replay_edge (number next : Nat) (bound : number < 4938) (nextBound : next < 4938)
    (site : (originRow number).index = 3360) (continuation : (originRow next).index = 3446) :
    originReplay number = some 1988 ∧ originReplay next = some 1989 ∧ 1989 ∈ (replayRow 1988).next := by
  have before := (origin_macro_unique number bound).2.2.1 site
  have after := (origin_macro_unique next nextBound).2.2.2 continuation
  subst number; subst next
  decide +kernel

theorem origin_helper_replay_edge (number next : Nat) (bound : number < 4938) (nextBound : next < 4938)
    (site : (originRow number).index = 1832) (continuation : (originRow next).index = 1889) :
    originReplay number = some 4420 ∧ originReplay next = some 4421 ∧ 4421 ∈ (replayRow 4420).next := by
  have before := (origin_macro_unique number bound).1 site
  have after := (origin_macro_unique next nextBound).2.1 continuation
  subst number; subst next
  decide +kernel

#print axioms origin_replay_facts
#print axioms origin_inline_replay_edge
end SDscan.Split.InlineIdent
