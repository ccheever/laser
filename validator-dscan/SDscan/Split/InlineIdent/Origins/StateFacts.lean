import SDscan.Split.InlineIdent.Origins.Check

/-! [inferred] Basic interpretations of origin-state lookups and intersections.
-- @ref LLP 0002.003#34-producers — interpret the proposed facts in ordinary propositions.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem origin_home_holds (a : EntryInput) (host : Addr) (facts : OriginState)
    (s : FragmentV1Machine.State) (holds : facts.Holds a host s) (offset : Nat) :
    (originHome facts offset).Holds a host (s.machine.mem.readLE (a.frames+BitVec.ofNat 64 offset) 8) := by
  unfold originHome
  cases found : facts.homes.find? (fun pair => pair.1 == offset) with
  | none =>
    simp only [Option.map_none,Option.getD_none]
    exact origin_unknown_holds a host _
  | some pair =>
    have member := List.mem_of_find?_eq_some found
    have same : pair.1 = offset := eq_of_beq (List.find?_some (p := fun pair : Nat × OriginFact => pair.1 == offset) found)
    simp only [Option.map_some,Option.getD_some]
    exact same ▸ holds.2.2.1 pair.1 pair.2 member

theorem origin_meet_holds (a : EntryInput) (host value : Addr) (old refined : OriginFact)
    (oldHolds : old.Holds a host value) (refinedHolds : refined.Holds a host value) :
    (originMeetFact old refined).Holds a host value := by
  refine ⟨?_,?_,?_,?_⟩
  · intro atom same
    cases actual : refined.exact with
    | none =>
      simp only [originMeetFact,actual,Option.orElse_none] at same
      exact oldHolds.1 atom same
    | some other =>
      simp only [originMeetFact,actual,Option.orElse_some,Option.some.injEq] at same
      subst other
      exact refinedHolds.1 atom actual
  · dsimp only [originMeetFact]
    have left := oldHolds.2.1
    have right := refinedHolds.2.1
    omega
  · intro upper same
    cases left : old.upper with
    | none =>
      cases right : refined.upper with
      | none => simp [originMeetFact,originOptionalMin,left,right] at same
      | some rhs =>
        have eq : rhs = upper := by simpa [originMeetFact,originOptionalMin,left,right] using same
        exact eq ▸ refinedHolds.2.2.1 rhs right
    | some lhs =>
      cases right : refined.upper with
      | none =>
        have eq : lhs = upper := by simpa [originMeetFact,originOptionalMin,left,right] using same
        exact eq ▸ oldHolds.2.2.1 lhs left
      | some rhs =>
        have eq : min lhs rhs = upper := by simpa [originMeetFact,originOptionalMin,left,right] using same
        have first := oldHolds.2.2.1 lhs left
        have second := refinedHolds.2.2.1 rhs right
        omega
  · intro upper same
    cases left : old.nUpper with
    | none =>
      cases right : refined.nUpper with
      | none => simp [originMeetFact,originOptionalMin,left,right] at same
      | some rhs =>
        have eq : rhs = upper := by simpa [originMeetFact,originOptionalMin,left,right] using same
        exact eq ▸ refinedHolds.2.2.2 rhs right
    | some lhs =>
      cases right : refined.nUpper with
      | none =>
        have eq : lhs = upper := by simpa [originMeetFact,originOptionalMin,left,right] using same
        exact eq ▸ oldHolds.2.2.2 lhs left
      | some rhs =>
        have eq : min lhs rhs = upper := by simpa [originMeetFact,originOptionalMin,left,right] using same
        have first := oldHolds.2.2.2 lhs left
        have second := refinedHolds.2.2.2 rhs right
        omega

#print axioms origin_home_holds
#print axioms origin_meet_holds
end SDscan.Split.InlineIdent
