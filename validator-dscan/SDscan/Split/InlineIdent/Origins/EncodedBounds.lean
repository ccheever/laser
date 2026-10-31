import SDscan.Split.InlineIdent.Origins.BoundsChecked

/-! [inferred] Decode the checked numeric bounds for a real graph-node invariant.
-- @ref LLP 0002.003#34-producers — quoted atom metadata has only its checked interpretation.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem origin_fact_bounds (number start : Nat) (known : (originFact number).exact = some (.frame start)) :
    start%8 = 0 ∧ start < 2^32 := by
  unfold originFact at known
  cases found : originData.facts[number]? with
  | none => simp [found] at known
  | some fact =>
    have bound : originAtomBounds fact = true := by
      have member := Array.mem_of_getElem? found
      exact Array.all_eq_true_iff_forall_mem.mp origin_data_bounds fact member
    simp only [found,Option.getD_some] at known
    simpa only [originAtomBounds,known,decide_eq_true_eq] using bound

theorem origin_gp_frame_bounds (number : Nat) (facts : OriginState)
    (atNode : originState number = some facts) (r : Reg) (start : Nat)
    (known : (originGP facts r).exact = some (.frame start)) : start%8 = 0 ∧ start < 2^32 := by
  unfold originState at atNode
  cases encoded : (originData.states[number/64]?.getD #[])[number%64]?.getD none with
  | none => simp [encoded] at atNode
  | some state =>
    simp only [encoded,Bind.bind,Option.bind_some,Pure.pure,Option.some.injEq] at atNode
    subst facts
    unfold originGP at known
    split at known
    · rename_i small
      simp only [Array.getElem?_map] at known
      cases got : state.gp[r.toNat]? with
      | none => simp [got] at known
      | some factId =>
        simp only [got,Option.map_some,Option.getD_some] at known
        exact origin_fact_bounds factId start known
    · simp [originLiteral] at known

#print axioms origin_gp_frame_bounds
end SDscan.Split.InlineIdent
