import SDscan.Split.InlineIdent.Origins.StateFacts

/-! [inferred] Interpret finite state entailment as implication on actual states.
-- @ref LLP 0002.003#34-producers — checked edges weaken facts only through proved implication.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem origin_reference_entails (strong weak : Option OriginOperand)
    (checked : originReferenceEntails strong weak = true) (operand : OriginOperand)
    (found : weak = some operand) : strong = some operand := by
  simp only [originReferenceEntails,found] at checked
  exact of_decide_eq_true checked

theorem origin_aliases_sound (a : EntryInput) (host : Addr) (facts : OriginState)
    (s : FragmentV1Machine.State) (holds : facts.Holds a host s) (left right : Fin 31)
    (checked : originAliases facts left.val right.val = true) :
    s.machine.x left = s.machine.x right := by
  simp only [originAliases,Bool.or_eq_true,decide_eq_true_eq,List.any_eq_true] at checked
  rcases checked with same | ⟨group,member,pair⟩
  · exact congrArg s.machine.x (Fin.ext same)
  · have members := Bool.and_eq_true_iff.mp pair
    exact holds.2.2.2.2.2 group member left.val (List.contains_iff_mem.mp members.1)
      right.val (List.contains_iff_mem.mp members.2) left.isLt right.isLt

theorem origin_state_entails_sound (a : EntryInput) (host : Addr) (strong weak : OriginState)
    (s : FragmentV1Machine.State) (holds : strong.Holds a host s)
    (checked : originStateEntails strong weak = true) : weak.Holds a host s := by
  simp only [originStateEntails,Bool.and_eq_true] at checked
  obtain ⟨⟨⟨⟨⟨sizes,registers⟩,homes⟩,comparisons⟩,truth⟩,aliases⟩ := checked
  refine ⟨(of_decide_eq_true sizes).2,?_,?_,?_,?_,?_⟩
  · intro r
    have item := List.all_eq_true.mp registers r.val (List.mem_range.mpr r.isLt)
    exact origin_entails_sound a host _ _ _ item (holds.2.1 r)
  · intro offset fact member
    have item := List.all_eq_true.mp homes (offset,fact) member
    exact origin_entails_sound a host _ _ _ item (origin_home_holds a host strong s holds offset)
  · intro comparison found
    simp only [originCompareEntails,found] at comparisons
    cases actual : strong.compare with
    | none => simp only [actual] at comparisons; contradiction
    | some source =>
      rw [actual] at comparisons
      simp only [Bool.and_eq_true] at comparisons
      obtain ⟨⟨⟨left,right⟩,leftFacts⟩,rightFacts⟩ := comparisons
      obtain ⟨lhs,rhs,flags,lhsHolds,rhsHolds,lhsRef,rhsRef⟩ := holds.2.2.2.1 source actual
      exact ⟨lhs,rhs,flags,origin_entails_sound a host lhs _ _ leftFacts lhsHolds,
        origin_entails_sound a host rhs _ _ rightFacts rhsHolds,
        fun operand equal => lhsRef operand (origin_reference_entails _ _ left operand equal),
        fun operand equal => rhsRef operand (origin_reference_entails _ _ right operand equal)⟩
  · intro r cond found
    rw [found] at truth
    exact holds.2.2.2.2.1 r cond (of_decide_eq_true truth)
  · intro group member left leftMember right rightMember leftBound rightBound
    have groups := List.all_eq_true.mp aliases group member
    have row := List.all_eq_true.mp groups left leftMember
    have item := List.all_eq_true.mp row right rightMember
    exact origin_aliases_sound a host strong s holds ⟨left,leftBound⟩ ⟨right,rightBound⟩ item

#print axioms origin_state_entails_sound
end SDscan.Split.InlineIdent
