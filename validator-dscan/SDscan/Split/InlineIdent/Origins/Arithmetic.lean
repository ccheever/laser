import SDscan.Split.InlineIdent.Origins.Entails

/-! [inferred] Arithmetic facts used by the cursor-origin interpretation.
-- @ref LLP 0002.003#34-producers — bounded arithmetic is justified before word wrapping is erased.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem origin_add_bounds (a : EntryInput) (host value : Addr) (fact : OriginFact) (amount : Nat)
    (holds : fact.Holds a host value) (bound : a.n+64 < 2^64)
    (upper : Int) (known : fact.nUpper = some upper) (margin : upper+(amount : Int) ≤ 64) :
    value.toNat+amount < 2^64 ∧
      (value+BitVec.ofNat 64 amount).toNat = value.toNat+amount := by
  have cursor := holds.2.2.2 upper known
  have small : value.toNat+amount < 2^64 := by omega
  exact ⟨small,Lower.add_toNat value amount (by omega)⟩

theorem origin_add_interval (a : EntryInput) (host value : Addr) (fact : OriginFact) (amount : Nat)
    (holds : fact.Holds a host value) (bound : a.n+64 < 2^64)
    (upper : Int) (known : fact.nUpper = some upper) (margin : upper+(amount : Int) ≤ 64) :
    OriginFact.Holds a host
      { lower := fact.lower+amount,upper := fact.upper.map (·+amount),nUpper := some (upper+(amount : Int)) }
      (value+BitVec.ofNat 64 amount) := by
  have numeric := (origin_add_bounds a host value fact amount holds bound upper known margin).2
  refine ⟨?_,?_,?_,?_⟩
  · intros; contradiction
  · dsimp only
    rw [numeric]
    exact Nat.add_le_add_right holds.2.1 amount
  · intro maximum same
    dsimp only at same
    cases given : fact.upper with
    | none => simp [given] at same
    | some current =>
      have equal : current+amount = maximum := by simpa only [given,Option.map_some,Option.some.injEq] using same
      have limit := holds.2.2.1 current given
      rw [numeric]
      omega
  · intro maximum same
    have equal : upper+(amount : Int) = maximum := Option.some.inj same
    have limit := holds.2.2.2 upper known
    rw [numeric]
    omega

theorem origin_add_holds (a : EntryInput) (host value : Addr) (fact : OriginFact) (amount : Nat)
    (holds : fact.Holds a host value) (bound : a.n+64 < 2^64) :
    (originAdd fact amount).Holds a host (value+BitVec.ofNat 64 amount) := by
  by_cases zero : amount = 0
  · subst amount
    simpa [originAdd] using holds
  · unfold originAdd
    rw [if_neg zero]
    cases atomEq : fact.exact with
    | none =>
      simp only [atomEq]
      cases nEq : fact.nUpper with
      | none => simp only [nEq,Option.bind_none,Option.isSome_none,ite_false]; exact origin_unknown_holds a host _
      | some upper =>
        simp only [nEq,Option.bind_some]
        split
        · rename_i margin
          exact origin_add_interval a host value fact amount holds bound upper nEq margin
        · simp only [Option.isSome_none,ite_false]; exact origin_unknown_holds a host _
    | some atom =>
      have actual := holds.1 atom atomEq
      cases atom with
      | literal number =>
        simp only [atomEq]
        rw [actual]
        simpa only [OriginAtom.value,BitVec.ofNat_toNat,BitVec.setWidth_eq] using
          origin_literal_holds a host ((BitVec.ofNat 64 number+BitVec.ofNat 64 amount).toNat) (BitVec.isLt _)
      | source | tokens | refusals | scratch | frames =>
        simp only [atomEq]
        rw [actual]
        exact origin_atom_holds a host _
      | frame offset =>
        simp only [atomEq]
        rw [actual]
        simpa only [OriginAtom.value,BitVec.ofNat_add,BitVec.add_assoc] using
          origin_atom_holds a host (.frame (offset+amount))
      | external region offset =>
        simp only [atomEq]
        rw [actual]
        simpa only [OriginAtom.value,BitVec.ofNat_add,BitVec.add_assoc] using
          origin_atom_holds a host (.external region (offset+amount))
      | size =>
        simp only [atomEq]
        split
        · rename_i equal
          subst amount
          rw [actual]
          simpa only [OriginAtom.value,BitVec.ofNat_add] using origin_atom_holds a host .length
        · cases nEq : fact.nUpper with
          | none => simp only [nEq,Option.bind_none,Option.isSome_none,ite_false]; exact origin_unknown_holds a host _
          | some upper =>
            simp only [nEq,Option.bind_some]
            split
            · rename_i margin
              exact origin_add_interval a host value fact amount holds bound upper nEq margin
            · simp only [Option.isSome_none,ite_false]; exact origin_unknown_holds a host _
      | length | capacity | host | code offset =>
        simp only [atomEq]
        cases nEq : fact.nUpper with
        | none => simp only [nEq,Option.bind_none,Option.isSome_none,ite_false]; exact origin_unknown_holds a host _
        | some upper =>
          simp only [nEq,Option.bind_some]
          split
          · rename_i margin
            exact origin_add_interval a host value fact amount holds bound upper nEq margin
          · simp only [Option.isSome_none,ite_false]; exact origin_unknown_holds a host _

theorem origin_sub_interval (a : EntryInput) (host value : Addr) (fact : OriginFact) (amount : Nat)
    (holds : fact.Holds a host value) (enough : amount ≤ fact.lower) :
    OriginFact.Holds a host
      { lower := fact.lower-amount,upper := fact.upper.map (·-amount),nUpper := fact.nUpper.map (·-(amount : Int)) }
      (value-BitVec.ofNat 64 amount) := by
  have lower := holds.2.1
  have small : amount < 2^64 := by have top := value.isLt; omega
  have encoded : (BitVec.ofNat 64 amount).toNat = amount := by
    rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt small]
  have numeric : (value-BitVec.ofNat 64 amount).toNat = value.toNat-amount := by
    rw [BitVec.toNat_sub_of_le (by rw [BitVec.le_def,encoded]; omega),encoded]
  refine ⟨?_,?_,?_,?_⟩
  · intros; contradiction
  · dsimp only
    rw [numeric]
    omega
  · intro maximum same
    dsimp only at same
    cases given : fact.upper with
    | none => simp [given] at same
    | some current =>
      have equal : current-amount = maximum := by simpa only [given,Option.map_some,Option.some.injEq] using same
      have limit := holds.2.2.1 current given
      rw [numeric]
      omega
  · intro maximum same
    dsimp only at same
    cases given : fact.nUpper with
    | none => simp [given] at same
    | some current =>
      have equal : current-(amount : Int) = maximum := by simpa only [given,Option.map_some,Option.some.injEq] using same
      have limit := holds.2.2.2 current given
      rw [numeric]
      omega

theorem origin_sub_holds (a : EntryInput) (host value : Addr) (fact : OriginFact) (amount : Nat)
    (holds : fact.Holds a host value) :
    (originSub fact amount).Holds a host (value-BitVec.ofNat 64 amount) := by
  unfold originSub
  split
  · rename_i number known
    have actual := holds.1 (.literal number) known
    rw [actual]
    simpa only [OriginAtom.value,BitVec.ofNat_toNat,BitVec.setWidth_eq] using
      origin_literal_holds a host ((BitVec.ofNat 64 number-BitVec.ofNat 64 amount).toNat) (BitVec.isLt _)
  · split
    · rename_i enough
      exact origin_sub_interval a host value fact amount holds enough
    · exact origin_unknown_holds a host _

#print axioms origin_add_holds
end SDscan.Split.InlineIdent
